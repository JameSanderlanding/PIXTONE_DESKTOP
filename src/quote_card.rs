//! Картинка цитаты 1080×1080 — порт `QuoteCard.kt` из мобильной версии:
//! обложка на весь кадр, затемняющий градиент, крупная цитата по центру,
//! подпись «исполнитель / трек» внизу и кавычка сверху.

use ab_glyph::{Font, FontArc, FontVec, PxScale, ScaleFont};
use image::{Rgba, RgbaImage};

/// Сторона готовой картинки (как `QUOTE_CARD_SIZE` в мобильной версии).
pub const CARD_SIZE: u32 = 1080;

/// Размер цитаты: S / M / L (как `QuoteTextSize`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum QuoteSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl QuoteSize {
    pub fn scale(self) -> f32 {
        match self {
            QuoteSize::Small => 0.8,
            QuoteSize::Medium => 1.0,
            QuoteSize::Large => 1.25,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            QuoteSize::Small => "S",
            QuoteSize::Medium => "M",
            QuoteSize::Large => "L",
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "S" | "SMALL" => QuoteSize::Small,
            "L" | "LARGE" => QuoteSize::Large,
            _ => QuoteSize::Medium,
        }
    }
}

/// Всё, что нужно для отрисовки.
pub struct CardSpec<'a> {
    pub quote: &'a str,
    pub title: &'a str,
    pub artist: &'a str,
    /// Путь к файлу обложки на диске (может быть пустым).
    pub artwork: Option<&'a str>,
    pub quote_font: &'a FontArc,
    /// Шрифты-запасные: первый, в котором есть нужный глиф (кириллица, CJK).
    pub fallbacks: &'a [FontArc],
    pub title_font: &'a FontArc,
    pub size: QuoteSize,
    pub background: [u8; 3],
    pub text: [u8; 3],
    pub accent: [u8; 3],
}

/// Раскладка цитаты: подобранный кегль и готовые строки.
pub struct TextLayout {
    pub font_size: f32,
    pub lines: Vec<String>,
    pub line_height: f32,
}

impl TextLayout {
    pub fn height(&self) -> f32 {
        self.lines.len() as f32 * self.line_height
    }
}

/// Загружает шрифт из файла. `None`, если файл не читается или не парсится.
pub fn load_font(path: &std::path::Path) -> Option<FontArc> {
    let bytes = std::fs::read(path).ok()?;
    FontVec::try_from_vec(bytes).ok().map(FontArc::new)
}

/// Загружает шрифт из памяти — для шрифтов, вшитых в бинарник.
pub fn load_font_bytes(bytes: &[u8]) -> Option<FontArc> {
    FontVec::try_from_vec(bytes.to_vec())
        .ok()
        .map(FontArc::new)
}

/// Есть ли в шрифте глиф для символа.
fn has_glyph(font: &FontArc, ch: char) -> bool {
    font.glyph_id(ch).0 != 0
}

/// Выбирает шрифт, в котором есть глиф: основной, иначе первый из запасных.
fn pick<'a>(primary: &'a FontArc, fallbacks: &'a [FontArc], ch: char) -> &'a FontArc {
    if has_glyph(primary, ch) {
        return primary;
    }
    for font in fallbacks {
        if has_glyph(font, ch) {
            return font;
        }
    }
    primary
}

/// Ширина строки в пикселях для заданного кегля (с учётом подмены шрифтов).
fn measure(font: &FontArc, fallbacks: &[FontArc], text: &str, px: f32) -> f32 {
    let mut width = 0.0;
    for ch in text.chars() {
        let chosen = pick(font, fallbacks, ch);
        let scaled = chosen.as_scaled(PxScale::from(px));
        width += scaled.h_advance(scaled.scaled_glyph(ch).id);
    }
    width
}

/// Переносит текст по словам, разрезая слишком длинные слова (порт `wrapQuoteText`).
fn wrap(font: &FontArc, fallbacks: &[FontArc], text: &str, max_width: f32, px: f32) -> Vec<String> {
    let mut result = Vec::new();
    for source in text.split('\n') {
        let words: Vec<&str> = source.split(' ').filter(|w| !w.is_empty()).collect();
        if words.is_empty() {
            result.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in words {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if measure(font, fallbacks, &candidate, px) <= max_width {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                result.push(std::mem::take(&mut line));
            }
            if measure(font, fallbacks, word, px) <= max_width {
                line = word.to_string();
                continue;
            }
            // Слово шире строки — режем по символам.
            let mut chunks = Vec::new();
            let mut current = String::new();
            for ch in word.chars() {
                let mut probe = current.clone();
                probe.push(ch);
                if !current.is_empty() && measure(font, fallbacks, &probe, px) > max_width {
                    chunks.push(std::mem::take(&mut current));
                    current.push(ch);
                } else {
                    current = probe;
                }
            }
            if !current.is_empty() {
                chunks.push(current);
            }
            if let Some(last) = chunks.pop() {
                for chunk in chunks {
                    result.push(chunk);
                }
                line = last;
            }
        }
        if !line.is_empty() {
            result.push(line);
        }
    }
    result
}

/// Подбирает кегль так, чтобы текст поместился в отведённую высоту (порт `fitQuoteText`).
pub fn fit_text(
    font: &FontArc,
    fallbacks: &[FontArc],
    text: &str,
    max_width: f32,
    max_height: f32,
    max_px: f32,
    min_px: f32,
    step: f32,
    line_height_factor: f32,
) -> TextLayout {
    let mut px = max_px;
    let fallback = || TextLayout {
        font_size: min_px,
        lines: wrap(font, fallbacks, text, max_width, min_px),
        line_height: min_px * line_height_factor,
    };
    while px > min_px {
        let lines = wrap(font, fallbacks, text, max_width, px);
        let line_height = px * line_height_factor;
        if lines.len() as f32 * line_height <= max_height {
            return TextLayout {
                font_size: px,
                lines,
                line_height,
            };
        }
        let next = (px - step).max(min_px);
        if (next - px).abs() < f32::EPSILON {
            break;
        }
        px = next;
    }
    fallback()
}

/// Обрезает строку многоточием, если она шире `max_width` (порт `ellipsize`).
fn ellipsize(font: &FontArc, fallbacks: &[FontArc], text: &str, max_width: f32, px: f32) -> String {
    if text.is_empty() || measure(font, fallbacks, text, px) <= max_width {
        return text.to_string();
    }
    let mut end = text.len();
    while end > 0 {
        let mut cut = end;
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        let candidate = format!("{}…", text[..cut].trim_end());
        if measure(font, fallbacks, &candidate, px) <= max_width {
            return candidate;
        }
        end = cut.saturating_sub(1);
    }
    "…".to_string()
}

fn blend(target: &mut Rgba<u8>, color: [u8; 3], alpha: u8) {
    let a = alpha as f32 / 255.0;
    for index in 0..3 {
        let base = target[index] as f32;
        target[index] = (base * (1.0 - a) + color[index] as f32 * a).round() as u8;
    }
    target[3] = target[3].max(alpha);
}

/// Рисует текст с наложением (простое альфа-смешивание).
fn draw_text(
    canvas: &mut RgbaImage,
    font: &FontArc,
    fallbacks: &[FontArc],
    text: &str,
    x: f32,
    baseline: f32,
    px: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let mut pen = x;
    for ch in text.chars() {
        let chosen = pick(font, fallbacks, ch);
        let scaled = chosen.as_scaled(PxScale::from(px));
        let glyph = scaled.scaled_glyph(ch);
        let advance = scaled.h_advance(glyph.id);
        if let Some(outline) = chosen.outline_glyph(glyph) {
            // px_bounds заданы относительно позиции глифа: (pen, baseline),
            // ось Y растёт вниз, поэтому верх буквы — baseline + min.y.
            let bounds = outline.px_bounds();
            let left = (pen + bounds.min.x).round() as i32;
            let top = (baseline + bounds.min.y).round() as i32;
            outline.draw(|gx, gy, coverage| {
                let px_x = left + gx as i32;
                let px_y = top + gy as i32;
                if px_x < 0 || px_y < 0 {
                    return;
                }
                let (px_x, px_y) = (px_x as u32, px_y as u32);
                if px_x >= canvas.width() || px_y >= canvas.height() {
                    return;
                }
                let value = (coverage * alpha as f32).round() as u8;
                if value == 0 {
                    return;
                }
                blend(canvas.get_pixel_mut(px_x, px_y), color, value);
            });
        }
        pen += advance;
    }
}

/// Готовая картинка цитаты.
pub fn render(spec: &CardSpec<'_>) -> RgbaImage {
    let size = CARD_SIZE;
    let mut canvas = RgbaImage::from_pixel(
        size,
        size,
        Rgba([
            spec.background[0],
            spec.background[1],
            spec.background[2],
            255,
        ]),
    );

    // Обложка на весь кадр (обрезка по большей стороне).
    if let Some(path) = spec.artwork.filter(|p| !p.trim().is_empty()) {
        if let Ok(cover) = image::open(path) {
            let cover = cover.to_rgba8();
            let scale =
                (size as f32 / cover.width() as f32).max(size as f32 / cover.height() as f32);
            let width = (cover.width() as f32 * scale).round() as u32;
            let height = (cover.height() as f32 * scale).round() as u32;
            let resized = image::imageops::resize(
                &cover,
                width.max(1),
                height.max(1),
                image::imageops::FilterType::Lanczos3,
            );
            let offset_x = (width as i32 - size as i32) / 2;
            let offset_y = (height as i32 - size as i32) / 2;
            for y in 0..size {
                for x in 0..size {
                    let sx = (x as i32 + offset_x).clamp(0, width as i32 - 1) as u32;
                    let sy = (y as i32 + offset_y).clamp(0, height as i32 - 1) as u32;
                    canvas.put_pixel(x, y, *resized.get_pixel(sx, sy));
                }
            }
            // Затемняющий градиент сверху вниз (как drawScrim).
            for y in 0..size {
                let t = y as f32 / size as f32;
                let alpha = if t < 0.45 {
                    70.0 + (105.0 - 70.0) * (t / 0.45)
                } else {
                    105.0 + (195.0 - 105.0) * ((t - 0.45) / 0.55)
                };
                for x in 0..size {
                    blend(canvas.get_pixel_mut(x, y), [0, 0, 0], alpha.round() as u8);
                }
            }
        }
    }

    let pad = size as f32 * 0.09;
    let max_width = size as f32 - pad * 2.0;

    // Подпись: исполнитель и название трека.
    let title_px = size as f32 * 0.045;
    let artist_px = size as f32 * 0.030;
    let title_baseline = size as f32 - pad;
    let mut footer_top = title_baseline - title_px;
    if !spec.artist.is_empty() {
        let artist_baseline = title_baseline - size as f32 * 0.076;
        let text = ellipsize(
            spec.title_font,
            spec.fallbacks,
            spec.artist,
            max_width,
            artist_px,
        );
        draw_text(
            &mut canvas,
            spec.title_font,
            spec.fallbacks,
            &text,
            pad,
            artist_baseline,
            artist_px,
            spec.accent,
            255,
        );
        footer_top = artist_baseline - artist_px;
    }
    if !spec.title.is_empty() {
        let text = ellipsize(
            spec.title_font,
            spec.fallbacks,
            spec.title,
            max_width,
            title_px,
        );
        draw_text(
            &mut canvas,
            spec.title_font,
            spec.fallbacks,
            &text,
            pad,
            title_baseline,
            title_px,
            spec.text,
            255,
        );
    }

    // Кавычка-акцент.
    let top = size as f32 * 0.09;
    let text_top;
    {
        let mark_px = size as f32 * 0.18;
        draw_text(
            &mut canvas,
            spec.quote_font,
            spec.fallbacks,
            "“",
            pad,
            top + mark_px * 0.72,
            mark_px,
            spec.accent,
            255,
        );
        text_top = top + mark_px * 0.62 + size as f32 * 0.035;
    }

    let bottom = footer_top - size as f32 * 0.07;
    if bottom <= text_top {
        return canvas;
    }

    let layout = fit_text(
        spec.quote_font,
        spec.fallbacks,
        spec.quote,
        size as f32 * 0.82,
        bottom - text_top,
        size as f32 * 0.07 * spec.size.scale(),
        size as f32 * 0.024,
        size as f32 * 0.004,
        1.32,
    );
    if layout.lines.is_empty() {
        return canvas;
    }

    // Блок по центру свободной области.
    let block_top = text_top + ((bottom - text_top) - layout.height()) / 2.0;
    for (index, line) in layout.lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let width = measure(spec.quote_font, spec.fallbacks, line, layout.font_size);
        let x = (size as f32 - width) / 2.0;
        let baseline = block_top + index as f32 * layout.line_height + layout.line_height * 0.78;
        draw_text(
            &mut canvas,
            spec.quote_font,
            spec.fallbacks,
            line,
            x,
            baseline,
            layout.font_size,
            spec.text,
            255,
        );
    }

    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_font() -> FontArc {
        // Шрифт вшит в бинарник — тест не зависит от рабочей папки.
        let bytes: &[u8] = include_bytes!("../assets/fonts/doto.ttf");
        load_font_bytes(bytes).expect("встроенный шрифт должен читаться")
    }

    #[test]
    fn quote_size_names_roundtrip() {
        assert_eq!(QuoteSize::from_name("S"), QuoteSize::Small);
        assert_eq!(QuoteSize::from_name("m"), QuoteSize::Medium);
        assert_eq!(QuoteSize::from_name("L"), QuoteSize::Large);
        assert_eq!(QuoteSize::from_name("что-то"), QuoteSize::Medium);
        assert!(QuoteSize::Large.scale() > QuoteSize::Small.scale());
    }

    #[test]
    fn wrap_splits_by_words() {
        let font = test_font();
        let lines = wrap(&font, &[], "one two three four five six", 200.0, 24.0);
        assert!(lines.len() > 1, "текст обязан переноситься: {lines:?}");
        assert!(lines.iter().all(|line| !line.is_empty()));
    }

    #[test]
    fn fit_text_shrinks_to_fit_height() {
        let font = test_font();
        let long = "слово ".repeat(120);
        let layout = fit_text(&font, &[], &long, 800.0, 300.0, 70.0, 20.0, 4.0, 1.32);
        assert!(layout.height() <= 300.0 + layout.line_height);
        assert!(layout.font_size >= 20.0);
    }

    #[test]
    fn fallback_font_covers_cyrillic() {
        // В Doto нет кириллицы — без fallback вместо букв были бы пустые места.
        let primary = test_font();
        let Some(fallback) = load_font(std::path::Path::new("C:/Windows/Fonts/segoeui.ttf")) else {
            return; // не Windows — проверка не применима
        };
        assert!(!has_glyph(&primary, 'ж'), "в Doto не должно быть кириллицы");
        assert!(
            has_glyph(&fallback, 'ж'),
            "в fallback должна быть кириллица"
        );
        let fallbacks = [fallback];
        let spec = CardSpec {
            quote: "жизнь",
            title: "трек",
            artist: "артист",
            artwork: None,
            quote_font: &primary,
            fallbacks: &fallbacks,
            title_font: &primary,
            size: QuoteSize::Medium,
            background: [0, 0, 0],
            text: [255, 255, 255],
            accent: [255, 60, 60],
        };
        let image = render(&spec);
        let bright = image
            .pixels()
            .filter(|p| p[0] > 190 && p[1] > 190 && p[2] > 190)
            .count();
        assert!(bright > 1000, "кириллица не отрисована: {bright}");
    }

    #[test]
    fn render_draws_quote_and_footer() {
        let font = test_font();
        let spec = CardSpec {
            quote: "Мы живём один раз",
            title: "Тестовый трек",
            artist: "Тестовый артист",
            artwork: None,
            quote_font: &font,
            fallbacks: &[],
            title_font: &font,
            size: QuoteSize::Medium,
            background: [0, 0, 0],
            text: [255, 255, 255],
            accent: [255, 60, 60],
        };
        let image = render(&spec);
        assert_eq!(image.width(), CARD_SIZE);
        assert_eq!(image.height(), CARD_SIZE);
        // На чёрном фоне обязан появиться светлый текст.
        let bright = image
            .pixels()
            .filter(|p| p[0] > 200 && p[1] > 200 && p[2] > 200)
            .count();
        assert!(
            bright > 1000,
            "текст не отрисован, светлых пикселей {bright}"
        );
    }

    #[test]
    fn render_uses_cover_image() {
        let font = test_font();
        let dir = std::env::temp_dir().join("pixton_quote_test");
        let _ = std::fs::create_dir_all(&dir);
        let cover_path = dir.join("cover.png");
        let cover = image::RgbaImage::from_pixel(64, 64, image::Rgba([10, 200, 90, 255]));
        cover.save(&cover_path).expect("сохранить обложку");

        let spec = CardSpec {
            quote: "цитата",
            title: "трек",
            artist: "артист",
            artwork: Some(cover_path.to_str().unwrap()),
            quote_font: &font,
            fallbacks: &[],
            title_font: &font,
            size: QuoteSize::Small,
            background: [0, 0, 0],
            text: [255, 255, 255],
            accent: [255, 60, 60],
        };
        let image = render(&spec);
        // Зелёный канал обложки должен доминировать в верхней части кадра.
        let top = image.get_pixel(CARD_SIZE / 2, 20);
        assert!(top[1] > top[0], "обложка не подложена: {top:?}");
        let _ = std::fs::remove_file(&cover_path);
    }
}
