#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod data;
mod dialogs;
mod dict;
mod dsp;
mod eq_source;
mod i18n;
mod metadata;
mod media_keys;
mod online;
mod player;
mod query_text;
mod quote_card;
mod screens;
mod settings;
mod source;
mod theme;
mod widgets;

use eframe::egui;

/// Каталог пользовательских шрифтов: %APPDATA%/Pixton/fonts
pub fn user_fonts_dir() -> std::path::PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("Pixton")
        .join("fonts")
}

/// Устанавливает встроенные шрифты плюс все пользовательские файлы из каталога шрифтов.
pub(crate) fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // Шрифты вшиты в бинарник: приложение не зависит от папки assets
    // и работает на любом компьютере после копирования одного exe.
    let bundled: [(&str, &[u8]); 3] = [
        ("doto", include_bytes!("../assets/fonts/doto.ttf")),
        ("pixel", include_bytes!("../assets/fonts/pixelify.ttf")),
        ("grotesk", include_bytes!("../assets/fonts/grotesk.ttf")),
    ];
    for (name, bytes) in bundled {
        fonts.font_data.insert(
            name.to_string(),
            egui::FontData::from_static(bytes).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Name(name.into()))
            .or_default()
            .push(name.to_string());
    }
    // Пользовательские шрифты: имя семейства = имя файла без расширения.
    let user_dir = user_fonts_dir();
    if let Ok(entries) = std::fs::read_dir(&user_dir) {
        let mut user_fonts: Vec<(String, std::path::PathBuf)> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
                    .unwrap_or(false)
            })
            .filter_map(|path| {
                let name = path.file_stem()?.to_string_lossy().to_string();
                Some((name, path))
            })
            .collect();
        user_fonts.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, path) in user_fonts {
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            fonts
                .font_data
                .insert(name.clone(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(egui::FontFamily::Name(name.clone().into()))
                .or_default()
                .push(name.clone());
        }
    }
    // Пользовательский шрифт, выбранный основным, применяется ко всему интерфейсу:
    // он ставится первым в список Proportional (если такой шрифт установлен).
    if let Ok(prefs_text) = std::fs::read_to_string(
        dirs::data_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("Pixton")
            .join("prefs.json"),
    ) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&prefs_text) {
            if let Some(body) = value.get("font_body").and_then(|v| v.as_str()) {
                if body != "system" && fonts.font_data.contains_key(body) {
                    let list = fonts
                        .families
                        .entry(egui::FontFamily::Proportional)
                        .or_default();
                    list.retain(|name| name != body);
                    list.insert(0, body.to_string());
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let system = [
            ("fallback_latin", "C:/Windows/Fonts/segoeui.ttf"),
            ("cjk_yahei", "C:/Windows/Fonts/msyh.ttc"),
            ("cjk_jp", "C:/Windows/Fonts/YuGothR.ttc"),
            ("cjk_kr", "C:/Windows/Fonts/malgun.ttf"),
        ];
        let mut fallbacks = Vec::new();
        for (name, path) in system {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            fonts
                .font_data
                .insert(name.to_string(), egui::FontData::from_owned(bytes).into());
            fallbacks.push(name.to_string());
        }
        for family in fonts.families.keys().cloned().collect::<Vec<_>>() {
            let list = fonts.families.entry(family).or_default();
            for name in &fallbacks {
                if !list.contains(name) {
                    list.push(name.clone());
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let system = [
            (
                "fallback_latin",
                "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            ),
            (
                "fallback_linux",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ),
        ];
        for (name, path) in system {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            fonts
                .font_data
                .insert(name.to_string(), egui::FontData::from_owned(bytes).into());
            for family in fonts.families.keys().cloned().collect::<Vec<_>>() {
                let list = fonts.families.entry(family).or_default();
                if !list.contains(&name.to_string()) {
                    list.push(name.to_string());
                }
            }
        }
    }
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    // Диагностический режим: прогон поиска обложек по библиотеке без GUI.
    // `pixton.exe --covers-report` пишет отчёт в %APPDATA%/Pixton/covers-report.txt
    if std::env::args().any(|a| a == "--covers-report") {
        // Необязательный список id: `--covers-report 419,465`
        let filter: Vec<i64> = std::env::args()
            .skip_while(|a| a != "--covers-report")
            .nth(1)
            .map(|value| {
                value
                    .split(',')
                    .filter_map(|part| part.trim().parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        run_covers_report(&filter);
        return Ok(());
    }
    // `--covers-debug "Artist|Title"` — показать кандидатов и что нашлось.
    if let Some(value) = std::env::args()
        .skip_while(|a| a != "--covers-debug")
        .nth(1)
    {
        let (artist, title) = value
            .split_once('|')
            .map(|(a, t)| (a.to_string(), t.to_string()))
            .unwrap_or_else(|| (String::new(), value.clone()));
        crate::metadata::debug_cover_search(&artist, &title);
        return Ok(());
    }
    // `--quote-card "цитата|Трек|Артист|обложка.png|out.png"` — проверка рендера.
    if let Some(value) = std::env::args().skip_while(|a| a != "--quote-card").nth(1) {
        let parts: Vec<&str> = value.split('|').collect();
        let quote = parts.first().copied().unwrap_or("");
        let title = parts.get(1).copied().unwrap_or("");
        let artist = parts.get(2).copied().unwrap_or("");
        let artwork = parts.get(3).copied().filter(|p| !p.is_empty());
        let out = parts.get(4).copied().unwrap_or("quote-card.png");
        // Шрифт вшит в бинарник — диагностика работает без папки assets.
        let font_bytes: &[u8] = include_bytes!("../assets/fonts/doto.ttf");
        let Some(font) = crate::quote_card::load_font_bytes(font_bytes) else {
            eprintln!("шрифт не загрузился");
            return Ok(());
        };
        let mut fallbacks: Vec<ab_glyph::FontArc> = Vec::new();
        for candidate in ["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/msyh.ttc"] {
            if let Some(f) = crate::quote_card::load_font(std::path::Path::new(candidate)) {
                fallbacks.push(f);
            }
        }
        let spec = crate::quote_card::CardSpec {
            quote,
            title,
            artist,
            artwork,
            quote_font: &font,
            fallbacks: &fallbacks,
            title_font: &font,
            size: crate::quote_card::QuoteSize::Medium,
            background: [10, 10, 10],
            text: [242, 242, 242],
            accent: [230, 60, 60],
        };
        let image = crate::quote_card::render(&spec);
        match image.save(out) {
            Ok(()) => println!("картинка: {out} ({}×{})", image.width(), image.height()),
            Err(error) => eprintln!("не сохранилось: {error}"),
        }
        return Ok(());
    }
    // `--lyrics-report` — прогон поиска текста по библиотеке без GUI.
    if std::env::args().any(|a| a == "--lyrics-report") {
        let filter: Vec<i64> = std::env::args()
            .skip_while(|a| a != "--lyrics-report")
            .nth(1)
            .map(|value| {
                value
                    .split(',')
                    .filter_map(|part| part.trim().parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        run_lyrics_report(&filter);
        return Ok(());
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([340.0, 360.0])
        .with_title("PIXTONE")
        .with_app_id("pixton");
    // Иконка приложения — как в мобильной версии (кольцо, точка, акцент).
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "PIXTONE",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            Ok(Box::new(app::PixtonApp::new(cc)))
        }),
    )
}

/// Иконка окна: PNG из `assets/icon.png`, вшитый в бинарник.
fn window_icon() -> Option<egui::IconData> {
    const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
    let image = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    Some(egui::IconData {
        rgba: image.as_raw().clone(),
        width: image.width(),
        height: image.height(),
    })
}

/// Прогоняет поиск обложек по всем локальным трекам из БД и пишет отчёт.
fn run_covers_report(filter: &[i64]) {
    use crate::data::Db;
    let data_dir = dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("Pixton");
    let db_path = data_dir.join("glyph.db");
    let Ok(db) = Db::open(&db_path) else {
        eprintln!("не удалось открыть БД: {}", db_path.display());
        return;
    };
    let tracks = db.load_tracks();
    let local: Vec<_> = tracks
        .iter()
        .filter(|t| !t.is_online() && (filter.is_empty() || filter.contains(&t.id)))
        .collect();
    println!("локальных треков: {}", local.len());
    let mut report = String::new();
    let mut found = 0usize;
    let mut missing = 0usize;
    for (index, track) in local.iter().enumerate() {
        let title = track.effective_title();
        let artist = track.effective_artist();
        let start = std::time::Instant::now();
        let result = crate::metadata::fetch_cover_with_source(&title, &artist);
        let elapsed = start.elapsed().as_millis();
        match &result {
            Ok((bytes, source)) => {
                found += 1;
                report.push_str(&format!(
                    "OK   [{}/{}] {} | {} | {} | {} байт | {} | {} мс\n",
                    index + 1,
                    local.len(),
                    artist,
                    title,
                    source,
                    bytes.len(),
                    short_hash(bytes),
                    elapsed
                ));
            }
            Err(error) => {
                missing += 1;
                report.push_str(&format!(
                    "FAIL [{}/{}] {} | {} | {} | {} мс\n",
                    index + 1,
                    local.len(),
                    artist,
                    title,
                    error,
                    elapsed
                ));
            }
        }
        print!("\r{}/{}", index + 1, local.len());
        use std::io::Write;
        let _ = std::io::stdout().flush();
    }
    let summary = format!(
        "\nИТОГО: найдено {found}, не найдено {missing}, всего {}\n",
        local.len()
    );
    println!("{summary}");
    report.push_str(&summary);
    // Сводка по источникам и дублям — чтобы видеть подставленные аватарки.
    let mut by_source: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    let mut by_hash: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for line in report.lines().filter(|l| l.starts_with("OK")) {
        let parts: Vec<&str> = line.split(" | ").collect();
        if parts.len() >= 6 {
            *by_source.entry(parts[2]).or_default() += 1;
            let label = format!("{} | {}", parts[0], parts[1]);
            by_hash.entry(parts[4].to_string()).or_default().push(label);
        }
    }
    let mut extra = String::from("\nИсточники:\n");
    for (source, count) in &by_source {
        extra.push_str(&format!("  {source}: {count}\n"));
    }
    let shared: Vec<_> = by_hash
        .iter()
        .filter(|(_, items)| items.len() > 1)
        .collect();
    extra.push_str(&format!(
        "\nОбщих картинок (подозрение на заглушку): {}\n",
        shared.len()
    ));
    for (hash, items) in shared {
        extra.push_str(&format!("  {hash} × {}:\n", items.len()));
        for item in items {
            extra.push_str(&format!("    {item}\n"));
        }
    }
    println!("{extra}");
    report.push_str(&extra);
    let out = data_dir.join("covers-report.txt");
    let _ = std::fs::write(&out, &report);
    println!("отчёт: {}", out.display());
}

/// Короткий хеш содержимого картинки (FNV-1a) для поиска дублей в отчёте.
fn short_hash(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes.iter().step_by(7) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Прогоняет поиск текста по локальным трекам и пишет отчёт.
fn run_lyrics_report(filter: &[i64]) {
    use crate::data::Db;
    let data_dir = dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("Pixton");
    let db_path = data_dir.join("glyph.db");
    let Ok(db) = Db::open(&db_path) else {
        eprintln!("не удалось открыть БД: {}", db_path.display());
        return;
    };
    let tracks = db.load_tracks();
    let local: Vec<_> = tracks
        .iter()
        .filter(|t| !t.is_online() && (filter.is_empty() || filter.contains(&t.id)))
        .collect();
    println!("локальных треков: {}", local.len());
    let mut report = String::new();
    let mut found = 0usize;
    let mut synced = 0usize;
    let mut missing = 0usize;
    for (index, track) in local.iter().enumerate() {
        let title = track.effective_title();
        let artist = track.effective_artist();
        let start = std::time::Instant::now();
        let result = crate::metadata::fetch_lyrics(&title, &artist);
        let elapsed = start.elapsed().as_millis();
        match result {
            Ok(lyrics) => {
                found += 1;
                if lyrics.synced {
                    synced += 1;
                }
                let preview = lyrics
                    .lines
                    .first()
                    .map(|line| line.text.chars().take(40).collect::<String>())
                    .unwrap_or_default();
                report.push_str(&format!(
                    "OK   [{}/{}] {} | {} | строк {} | {} | {} мс | {}\n",
                    index + 1,
                    local.len(),
                    artist,
                    title,
                    lyrics.lines.len(),
                    if lyrics.synced { "SYNC" } else { "plain" },
                    elapsed,
                    preview
                ));
            }
            Err(error) => {
                missing += 1;
                report.push_str(&format!(
                    "FAIL [{}/{}] {} | {} | {} | {} мс\n",
                    index + 1,
                    local.len(),
                    artist,
                    title,
                    error,
                    elapsed
                ));
            }
        }
        print!("\r{}/{}", index + 1, local.len());
        use std::io::Write;
        let _ = std::io::stdout().flush();
    }
    let summary = format!(
        "\nИТОГО: найдено {found} (синхронизированных {synced}), не найдено {missing}, всего {}\n",
        local.len()
    );
    println!("{summary}");
    report.push_str(&summary);
    let out = data_dir.join("lyrics-report.txt");
    let _ = std::fs::write(&out, &report);
    println!("отчёт: {}", out.display());
}
