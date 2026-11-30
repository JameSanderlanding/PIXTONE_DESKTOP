use crate::data::{parse_lyrics, Lyrics};
use once_cell::sync::Lazy;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) PIXTONE/2.1.1";

static AGENT: Lazy<ureq::Agent> = Lazy::new(|| {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .timeout(Duration::from_secs(25))
        .user_agent(USER_AGENT)
        .build()
});

/// Ограничитель запросов к Genius (как GeniusGate в мобильной версии):
/// не чаще одного раза в 2,2 с, плюс пауза после 429/403.
static GENIUS_GATE: Lazy<std::sync::Mutex<GeniusGate>> =
    Lazy::new(|| std::sync::Mutex::new(GeniusGate::default()));

#[derive(Default)]
struct GeniusGate {
    last_request: Option<std::time::Instant>,
    blocked_until: Option<std::time::Instant>,
}

const GENIUS_MIN_INTERVAL: Duration = Duration::from_millis(2200);
const GENIUS_BLOCK_429: Duration = Duration::from_secs(180);
const GENIUS_BLOCK_403: Duration = Duration::from_secs(600);

impl GeniusGate {
    fn is_blocked(&self) -> bool {
        self.blocked_until
            .map(|until| std::time::Instant::now() < until)
            .unwrap_or(false)
    }

    fn wait_slot(&mut self) {
        if let Some(last) = self.last_request {
            let elapsed = last.elapsed();
            if elapsed < GENIUS_MIN_INTERVAL {
                std::thread::sleep(GENIUS_MIN_INTERVAL - elapsed);
            }
        }
        self.last_request = Some(std::time::Instant::now());
    }

    fn block(&mut self, code: u16) {
        let duration = if code == 403 {
            GENIUS_BLOCK_403
        } else {
            GENIUS_BLOCK_429
        };
        let until = std::time::Instant::now() + duration;
        self.blocked_until = Some(match self.blocked_until {
            Some(existing) if existing > until => existing,
            _ => until,
        });
    }
}

/// Запрос к Genius с соблюдением интервала и учётом блокировки.
fn genius_get_json(url: &str, query: &str) -> Result<Value, String> {
    let mut gate = match GENIUS_GATE.lock() {
        Ok(gate) => gate,
        Err(poisoned) => poisoned.into_inner(),
    };
    if gate.is_blocked() {
        return Err("Genius временно недоступен".to_string());
    }
    gate.wait_slot();
    drop(gate);

    let result = AGENT
        .get(url)
        .query("q", query)
        .query("per_page", "5")
        .call();
    match result {
        Ok(response) => response.into_json().map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, _)) => {
            if code == 429 || code == 403 {
                if let Ok(mut gate) = GENIUS_GATE.lock() {
                    gate.block(code);
                }
            }
            Err(format!("Genius: HTTP {code}"))
        }
        Err(error) => Err(error.to_string()),
    }
}

/// Диагностика: показывает варианты запроса и что отвечает каждый источник.
pub fn debug_cover_search(artist: &str, title: &str) {
    let candidates = crate::query_text::build_search_candidates_with_translit(artist, title);
    println!("=== {} | {} ===", artist, title);
    for (index, (a, t)) in candidates.iter().enumerate() {
        let query = format!("{a} {t}").trim().to_string();
        println!("[{index}] query={query:?}");
        match genius_cover(&query, a, t) {
            Ok(Some(url)) => println!("    genius: {url}"),
            Ok(None) => println!("    genius: нет"),
            Err(error) => println!("    genius: ошибка {error}"),
        }
        match deezer_cover(&query, a, t) {
            Ok(Some(url)) => println!("    deezer: {url}"),
            Ok(None) => println!("    deezer: нет"),
            Err(error) => println!("    deezer: ошибка {error}"),
        }
        match itunes_cover(&query, a, t) {
            Ok(Some(url)) => println!("    itunes: {url}"),
            Ok(None) => println!("    itunes: нет"),
            Err(error) => println!("    itunes: ошибка {error}"),
        }
    }
    println!("--- итог ---");
    match fetch_cover(title, artist) {
        Ok(bytes) => println!("найдено: {} байт", bytes.len()),
        Err(error) => println!("не найдено: {error}"),
    }
}

/// Результат одного источника: простой текст и (возможно) синхронизированный LRC.
#[derive(Clone, Default)]
struct LyricsResult {
    plain: Option<Lyrics>,
    synced: Option<Lyrics>,
}

impl LyricsResult {
    fn is_empty(&self) -> bool {
        self.plain.is_none() && self.synced.is_none()
    }

    /// Итоговый текст для показа: синхронизированный важнее простого.
    fn best(self) -> Option<Lyrics> {
        match (self.synced, self.plain) {
            (Some(synced), _) => Some(synced),
            (None, Some(plain)) => Some(plain),
            (None, None) => None,
        }
    }
}

/// Время ожидания синхронизированного варианта, если первым пришёл простой текст.
const SYNC_GRACE_MS: u64 = 1_500;
/// Сколько всего ждём первый ответ.
const FIRST_RESULT_TIMEOUT_MS: u64 = 30_000;
/// Genius стартует с задержкой, чтобы быстрые источники успели ответить.
const GENIUS_HEAD_START_MS: u64 = 600;

/// Поиск текста как в мобильной версии: четыре источника идут параллельно,
/// первый ответ попадает в канал; синхронизированный текст имеет приоритет
/// (если первым пришёл простой — ещё 1,5 с ждём синхронизированный).
pub fn fetch_lyrics(title: &str, artist: &str) -> Result<Lyrics, String> {
    let raw_artist = artist.trim().to_string();
    let raw_title = title.trim().to_string();
    if raw_title.is_empty() {
        return Err("Нет названия трека".to_string());
    }
    let candidates =
        crate::query_text::build_search_candidates_with_translit(&raw_artist, &raw_title);
    if candidates.is_empty() {
        return Err("Текст не найден".to_string());
    }

    // Флаг отмены: как только ответ найден, остальные потоки прекращают работу.
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::channel::<LyricsResult>();
    let mut handles = Vec::with_capacity(4);

    // 1) LRCLIB /api/get — точное совпадение (с вариантами артиста).
    {
        let tx = tx.clone();
        let cancel = cancel.clone();
        let candidates = candidates.clone();
        handles.push(std::thread::spawn(move || {
            if let Some(result) = lrclib_exact_all(&candidates, &cancel) {
                if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = tx.send(result);
                }
            }
        }));
    }
    // 2) LRCLIB /api/search — со скорингом релевантности.
    {
        let tx = tx.clone();
        let cancel = cancel.clone();
        let candidates = candidates.clone();
        handles.push(std::thread::spawn(move || {
            if let Some(result) = lrclib_search_all(&candidates, &cancel) {
                if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = tx.send(result);
                }
            }
        }));
    }
    // 3) lyrics.ovh — только простой текст.
    {
        let tx = tx.clone();
        let cancel = cancel.clone();
        let candidates = candidates.clone();
        handles.push(std::thread::spawn(move || {
            if let Some(result) = lyrics_ovh_all(&candidates, &cancel) {
                if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = tx.send(result);
                }
            }
        }));
    }
    // 4) Genius — с задержкой, чтобы не тратить лимит, если уже нашли текст.
    {
        let tx = tx.clone();
        let cancel = cancel.clone();
        let candidates = candidates.clone();
        handles.push(std::thread::spawn(move || {
            let mut slept = 0u64;
            while slept < GENIUS_HEAD_START_MS {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
                slept += 100;
            }
            if let Some(result) = genius_all(&candidates, &cancel) {
                if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = tx.send(result);
                }
            }
        }));
    }
    drop(tx);

    let deadline = std::time::Instant::now() + Duration::from_millis(FIRST_RESULT_TIMEOUT_MS);
    let mut first: Option<LyricsResult> = None;
    // Ждём первый непустой результат.
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        match rx.recv_timeout(left) {
            Ok(result) if !result.is_empty() => {
                first = Some(result);
                break;
            }
            Ok(_) => continue,
            Err(_) => break,
        }
    }
    let Some(first) = first else {
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        return Err("Текст не найден".to_string());
    };
    // Первый уже синхронизированный — сразу победа.
    if first.synced.is_some() {
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        return Ok(first.best().expect("непустой результат"));
    }
    // Иначе ждём синхронизированный вариант короткое время.
    let sync_deadline = std::time::Instant::now() + Duration::from_millis(SYNC_GRACE_MS);
    loop {
        let left = sync_deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        match rx.recv_timeout(left) {
            Ok(result) if result.synced.is_some() => {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                return Ok(result.best().expect("есть синхронизированный"));
            }
            Ok(_) => continue,
            Err(_) => break,
        }
    }
    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(first.best().expect("непустой результат"))
}

fn cancelled(cancel: &std::sync::atomic::AtomicBool) -> bool {
    cancel.load(std::sync::atomic::Ordering::Relaxed)
}

/// Варианты артиста для точного запроса: как есть, без пробелов после запятых,
/// с пробелами и только первый артист.
fn artist_variants(artist: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |value: String| {
        let value = value.trim().to_string();
        if !value.is_empty() && !out.contains(&value) {
            out.push(value);
        }
    };
    push(artist.to_string());
    push(artist.replace(", ", ","));
    push(artist.replace(',', ", "));
    push(crate::query_text::first_artist(artist));
    out
}

fn lrclib_exact_all(
    candidates: &[(String, String)],
    cancel: &std::sync::atomic::AtomicBool,
) -> Option<LyricsResult> {
    const MAX_GET_ATTEMPTS: usize = 8;
    let mut attempts = 0usize;
    for (index, (artist, title)) in candidates.iter().enumerate() {
        let pairs: Vec<(String, String)> = if index == 0 {
            artist_variants(artist)
                .into_iter()
                .map(|value| (value, title.clone()))
                .collect()
        } else {
            vec![(artist.clone(), title.clone())]
        };
        for (artist, title) in pairs {
            if attempts >= MAX_GET_ATTEMPTS || cancelled(cancel) {
                return None;
            }
            attempts += 1;
            if let Some(result) = lrclib_get(&artist, &title) {
                return Some(result);
            }
        }
    }
    None
}

/// Точный запрос LRCLIB: `/api/get` по артисту и названию.
fn lrclib_get(artist: &str, title: &str) -> Option<LyricsResult> {
    if artist.trim().is_empty() {
        return None;
    }
    let body: Value = AGENT
        .get("https://lrclib.net/api/get")
        .query("artist_name", artist)
        .query("track_name", title)
        .call()
        .ok()?
        .into_json()
        .ok()?;
    if body
        .get("instrumental")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return None;
    }
    let result = lrclib_result(&body);
    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

fn lrclib_search_all(
    candidates: &[(String, String)],
    cancel: &std::sync::atomic::AtomicBool,
) -> Option<LyricsResult> {
    for (artist, title) in candidates {
        if cancelled(cancel) {
            return None;
        }
        if let Some(result) = lrclib_search(artist, title) {
            return Some(result);
        }
    }
    None
}

/// Поиск LRCLIB со скорингом: берём самый релевантный результат, а не первый.
fn lrclib_search(artist: &str, title: &str) -> Option<LyricsResult> {
    let query = format!("{artist} {title}").trim().to_string();
    if query.is_empty() {
        return None;
    }
    let body: Value = AGENT
        .get("https://lrclib.net/api/search")
        .query("q", &query)
        .call()
        .ok()?
        .into_json()
        .ok()?;
    let items = body.as_array()?.clone();
    let mut best: Option<LyricsResult> = None;
    let mut best_score = -1i32;
    for item in &items {
        if item
            .get("instrumental")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let result = lrclib_result(item);
        if result.is_empty() {
            continue;
        }
        let candidate_artist = item
            .get("artistName")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let candidate_title = item
            .get("trackName")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let mut score =
            crate::query_text::result_score(candidate_artist, candidate_title, artist, title);
        if score == 0 {
            continue;
        }
        if result.synced.is_some() {
            score += 1;
        }
        if score > best_score {
            best_score = score;
            best = Some(result);
        }
    }
    best
}

fn lrclib_result(json: &Value) -> LyricsResult {
    let plain = json
        .get("plainLyrics")
        .and_then(Value::as_str)
        .map(parse_lyrics)
        .filter(|lyrics| !lyrics.lines.is_empty());
    let synced = json
        .get("syncedLyrics")
        .and_then(Value::as_str)
        .map(parse_lyrics)
        .filter(|lyrics| lyrics.synced && !lyrics.lines.is_empty());
    LyricsResult { plain, synced }
}

fn lyrics_ovh_all(
    candidates: &[(String, String)],
    cancel: &std::sync::atomic::AtomicBool,
) -> Option<LyricsResult> {
    for (artist, title) in candidates {
        if cancelled(cancel) {
            return None;
        }
        if let Some(result) = lyrics_ovh(artist, title) {
            return Some(result);
        }
    }
    None
}

fn lyrics_ovh(artist: &str, title: &str) -> Option<LyricsResult> {
    if artist.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://api.lyrics.ovh/v1/{}/{}",
        encode(artist),
        encode(title)
    );
    let body: Value = AGENT.get(&url).call().ok()?.into_json().ok()?;
    let text = body.get("lyrics").and_then(Value::as_str)?;
    if text.trim().is_empty() {
        return None;
    }
    let lyrics = parse_lyrics(text);
    if lyrics.lines.is_empty() {
        return None;
    }
    Some(LyricsResult {
        plain: Some(lyrics),
        synced: None,
    })
}

fn genius_all(
    candidates: &[(String, String)],
    cancel: &std::sync::atomic::AtomicBool,
) -> Option<LyricsResult> {
    for (artist, title) in candidates {
        if cancelled(cancel) {
            return None;
        }
        if crate::query_text::is_unknown_artist(artist) {
            continue;
        }
        if let Some(result) = genius_lyrics(artist, title) {
            return Some(result);
        }
    }
    None
}

pub fn fetch_cover(title: &str, artist: &str) -> Result<Vec<u8>, String> {
    fetch_cover_with_source(title, artist).map(|(bytes, _)| bytes)
}

/// То же, что `fetch_cover`, но сообщает, какой источник дал обложку.
pub fn fetch_cover_with_source(
    title: &str,
    artist: &str,
) -> Result<(Vec<u8>, &'static str), String> {
    // Как в мобильной версии: сначала очищаем артиста и название,
    // затем перебираем варианты запроса (включая «Artist - Title» и транслит).
    let raw_artist = artist.trim().to_string();
    let raw_title = title.trim().to_string();
    if raw_title.is_empty() {
        return Err("Нет названия трека".to_string());
    }
    let candidates =
        crate::query_text::build_search_candidates_with_translit(&raw_artist, &raw_title);
    if candidates.is_empty() {
        return Err("Обложка не найдена".to_string());
    }
    // Genius ограничиваем несколькими попытками на трек (как в мобильной версии:
    // пробуем, пока не кончатся варианты запроса, но не больше лимита).
    let mut genius_attempts = 0usize;
    const MAX_GENIUS_ATTEMPTS: usize = 4;
    for (candidate_artist, candidate_title) in &candidates {
        let query = format!("{candidate_artist} {candidate_title}")
            .trim()
            .to_string();
        if query.is_empty() {
            continue;
        }
        // Genius — приоритетный источник.
        if genius_attempts < MAX_GENIUS_ATTEMPTS
            && !crate::query_text::is_unknown_artist(candidate_artist)
        {
            // Попытку засчитываем только если Genius реально ответил:
            // при блокировке/сетевой ошибке вариант не «сгорает».
            match genius_cover(&query, candidate_artist, candidate_title) {
                Ok(Some(url)) => {
                    genius_attempts += 1;
                    if let Ok(bytes) = download(&url) {
                        return Ok((bytes, "genius"));
                    }
                }
                Ok(None) => genius_attempts += 1,
                Err(_) => {}
            }
        }
        if let Ok(Some(url)) = deezer_cover(&query, candidate_artist, candidate_title) {
            if let Ok(bytes) = download(&url) {
                return Ok((bytes, "deezer"));
            }
        }
        if let Ok(Some(url)) = itunes_cover(&query, candidate_artist, candidate_title) {
            if let Ok(bytes) = download(&url) {
                return Ok((bytes, "itunes"));
            }
        }
    }
    Err("Обложка не найдена".to_string())
}

/// Ищет обложку на Genius и выбирает наиболее релевантный результат по скорингу.
/// API уже отдаёт полноразмерную ссылку (song_art_image_url), поэтому её не трогаем:
/// переписывание размера вручную иногда приводит к 403.
fn genius_cover(
    query: &str,
    wanted_artist: &str,
    wanted_title: &str,
) -> Result<Option<String>, String> {
    let body: Value = genius_get_json("https://genius.com/api/search/multi", query)?;
    let sections = body
        .get("response")
        .and_then(|r| r.get("sections"))
        .and_then(Value::as_array);
    let Some(sections) = sections else {
        return Ok(None);
    };
    let mut best: Option<String> = None;
    let mut best_score = -1i32;
    for section in sections {
        let hits = section.get("hits").and_then(Value::as_array);
        let Some(hits) = hits else {
            continue;
        };
        for hit in hits {
            let Some(result) = hit.get("result") else {
                continue;
            };
            if result.get("_type").and_then(Value::as_str) != Some("song") {
                continue;
            }
            let url = result
                .get("song_art_image_url")
                .or_else(|| result.get("song_art_image_thumbnail_url"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !url.starts_with("https://") {
                continue;
            }
            let candidate_artist = result
                .get("primary_artist")
                .and_then(|a| a.get("name"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            let candidate_title = result
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let score = crate::query_text::result_score(
                candidate_artist,
                candidate_title,
                wanted_artist,
                wanted_title,
            );
            if score == 0 {
                continue;
            }
            if score > best_score {
                best_score = score;
                best = Some(url.to_string());
            }
        }
    }
    Ok(best)
}

/// Текст с Genius: выбирает песню по скорингу и вытаскивает блоки data-lyrics-container.
fn genius_lyrics(artist: &str, title: &str) -> Option<LyricsResult> {
    let query = format!("{artist} {title}").trim().to_string();
    let body: Value = genius_get_json("https://genius.com/api/search/multi", &query).ok()?;
    // Ищем лучший результат по тому же скорингу, что и обложки.
    let mut best: Option<(i32, String)> = None;
    if let Some(sections) = body
        .get("response")
        .and_then(|r| r.get("sections"))
        .and_then(Value::as_array)
    {
        for section in sections {
            let Some(hits) = section.get("hits").and_then(Value::as_array) else {
                continue;
            };
            for hit in hits {
                let Some(result) = hit.get("result") else {
                    continue;
                };
                if result.get("_type").and_then(Value::as_str) != Some("song") {
                    continue;
                }
                let Some(url) = result.get("url").and_then(Value::as_str) else {
                    continue;
                };
                let candidate_title = result
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let candidate_artist = result
                    .get("primary_artist")
                    .and_then(|a| a.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let score = crate::query_text::result_score(
                    candidate_artist,
                    candidate_title,
                    artist,
                    title,
                );
                if score == 0 {
                    continue;
                }
                if best.as_ref().map(|(best, _)| score > *best).unwrap_or(true) {
                    best = Some((score, url.to_string()));
                }
            }
        }
    }
    let page_url = best.map(|(_, url)| url)?;

    let html = AGENT.get(&page_url).call().ok()?.into_string().ok()?;
    let text = extract_genius_lyrics(&html);
    if text.trim().is_empty() {
        return None;
    }
    let lyrics = parse_lyrics(&text);
    if lyrics.lines.is_empty() {
        return None;
    }
    Some(LyricsResult {
        plain: Some(lyrics),
        synced: None,
    })
}

/// Вырезает html-блоки с текстом песни и превращает их в простой текст.
fn extract_genius_lyrics(html: &str) -> String {
    const MARKER: &str = "data-lyrics-container=\"true\"";
    let mut parts: Vec<String> = Vec::new();
    let mut pos = 0usize;
    while let Some(index) = html[pos..].find(MARKER) {
        let hit = pos + index;
        let start = html[..hit].rfind('<').unwrap_or(hit);
        let end = balanced_div_end(html, start);
        if end <= start {
            break;
        }
        let block = remove_excluded_divs(&html[start..end]);
        let text = lyrics_block_to_text(&block);
        if !text.is_empty() {
            parts.push(text);
        }
        pos = end;
    }
    parts.join("\n\n")
}

/// Возвращает индекс сразу за закрывающим </div> блока, начинающегося в `start`.
fn balanced_div_end(html: &str, start: usize) -> usize {
    let mut i = start;
    let mut depth = 0i32;
    let mut opened = false;
    while i < html.len() {
        if html[i..].starts_with("<div") {
            depth += 1;
            opened = true;
            i += 4;
            continue;
        }
        if html[i..].starts_with("</div>") {
            depth -= 1;
            i += 6;
            if opened && depth == 0 {
                return i;
            }
            continue;
        }
        i += 1;
    }
    html.len()
}

/// Удаляет из блока вложенные div с data-exclude-from-selection (плашки, переводы).
fn remove_excluded_divs(block: &str) -> String {
    const EXCLUDE: &str = "data-exclude-from-selection=\"true\"";
    let mut out = block.to_string();
    while let Some(index) = out.find(EXCLUDE) {
        let start = out[..index].rfind('<').unwrap_or(index);
        let end = balanced_div_end(&out, start);
        if end <= start {
            break;
        }
        out.replace_range(start..end, "");
    }
    out
}

fn lyrics_block_to_text(block: &str) -> String {
    let body = match block.find('>') {
        Some(index) => &block[index + 1..],
        None => return String::new(),
    };
    let mut text = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(index) = rest.find('<') {
        text.push_str(&rest[..index]);
        let tail = &rest[index..];
        if tail.starts_with("<br") {
            text.push('\n');
        } else if tail.starts_with("</p") || tail.starts_with("<p") {
            text.push('\n');
        }
        match tail.find('>') {
            Some(end) => rest = &tail[end + 1..],
            None => {
                rest = "";
                break;
            }
        }
    }
    text.push_str(rest);
    let decoded = crate::online::decode_entities(&text);
    let mut lines: Vec<&str> = Vec::new();
    let mut blank = 0usize;
    for raw in decoded.lines() {
        let line = raw.trim_end();
        if line.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        lines.push(line);
    }
    lines.join("\n").trim().to_string()
}

/// Убирает содержимое круглых скобок и лишние разделители (используется cover-логикой).
#[allow(dead_code)]
fn strip_cover_noise(text: &str) -> String {
    let without = crate::data::strip_parentheses(text);
    let mut out = String::with_capacity(without.len());
    let mut gap = false;
    for ch in without.chars() {
        if ch.is_whitespace() || matches!(ch, '-' | '–' | '—' | '_' | ',' | ';' | '/' | '|') {
            gap = true;
        } else {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            out.push(ch);
        }
    }
    out.trim().to_string()
}

/// Ищет обложку в Deezer и выбирает наиболее релевантный результат по скорингу.
/// (Как в мобильной версии — второй источник после Genius.)
fn deezer_cover(
    query: &str,
    wanted_artist: &str,
    wanted_title: &str,
) -> Result<Option<String>, String> {
    let body: Value = AGENT
        .get("https://api.deezer.com/search")
        .query("q", query)
        .query("limit", "10")
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let mut best: Option<String> = None;
    let mut best_score = -1i32;
    for item in body
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(album) = item.get("album") else {
            continue;
        };
        let mut url: Option<&str> = None;
        for key in ["cover_xl", "cover_big", "cover_medium"] {
            if let Some(value) = album.get(key).and_then(Value::as_str) {
                if value.starts_with("https://") {
                    url = Some(value);
                    break;
                }
            }
        }
        let Some(url) = url else {
            continue;
        };
        let candidate_artist = item
            .get("artist")
            .and_then(|a| a.get("name"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let candidate_title = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let score = crate::query_text::result_score(
            candidate_artist,
            candidate_title,
            wanted_artist,
            wanted_title,
        );
        if score == 0 {
            continue;
        }
        if score > best_score {
            best_score = score;
            best = Some(url.to_string());
        }
    }
    Ok(best)
}

/// Ищет обложку в iTunes и выбирает наиболее релевантный результат по скорингу.
/// Второй проход — с `country=RU`, как в мобильной версии.
fn itunes_cover(
    query: &str,
    wanted_artist: &str,
    wanted_title: &str,
) -> Result<Option<String>, String> {
    if let Some(url) = itunes_cover_country(query, wanted_artist, wanted_title, None)? {
        return Ok(Some(url));
    }
    itunes_cover_country(query, wanted_artist, wanted_title, Some("RU"))
}

fn itunes_cover_country(
    query: &str,
    wanted_artist: &str,
    wanted_title: &str,
    country: Option<&str>,
) -> Result<Option<String>, String> {
    let mut request = AGENT
        .get("https://itunes.apple.com/search")
        .query("term", query)
        .query("media", "music")
        .query("entity", "song")
        .query("limit", "10");
    if let Some(country) = country {
        request = request.query("country", country);
    }
    let body: Value = request
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let mut best: Option<String> = None;
    let mut best_score = -1i32;
    for item in body
        .get("results")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(url) = item.get("artworkUrl100").and_then(Value::as_str) else {
            continue;
        };
        if url.trim().is_empty() {
            continue;
        }
        let candidate_artist = item
            .get("artistName")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let candidate_title = item
            .get("trackName")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let score = crate::query_text::result_score(
            candidate_artist,
            candidate_title,
            wanted_artist,
            wanted_title,
        );
        if score == 0 {
            continue;
        }
        if score > best_score {
            best_score = score;
            best = Some(url.replace("100x100bb", "600x600bb"));
        }
    }
    Ok(best)
}

fn download(url: &str) -> Result<Vec<u8>, String> {
    let response = AGENT.get(url).call().map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    response
        .into_reader()
        .take(16 * 1024 * 1024)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() < 512 {
        return Err("Пустой ответ".to_string());
    }
    let image = data.starts_with(&[0xFF, 0xD8]) || data.starts_with(b"\x89PNG");
    if !image {
        return Err("Ответ не является изображением".to_string());
    }
    Ok(data)
}

fn encode(text: &str) -> String {
    let mut result = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(byte as char);
            }
            _ => result.push_str(&format!("%{byte:02X}")),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_spaces_and_cyrillic() {
        assert_eq!(encode("a b"), "a%20b");
        assert_eq!(encode("текст"), "%D1%82%D0%B5%D0%BA%D1%81%D1%82");
    }

    #[test]
    fn genius_lyrics_extraction() {
        let html = r#"<div data-lyrics-container="true" class="x">
<div data-exclude-from-selection="true"><span>12 Contributors</span></div>
<p>[Verse 1]<br/>First line<br/>Second line</p>
<p></p>
<p>[Chorus]<br/>Third &amp; fourth</p>
</div><div data-lyrics-container="true"><p>[Outro]<br/>Fifth</p></div>"#;
        let text = extract_genius_lyrics(html);
        assert!(!text.contains("Contributors"));
        assert!(text.contains("First line"));
        assert!(text.contains("Third & fourth"));
        assert!(text.contains("Fifth"));
        // parse_lyrics выбрасывает [Verse]/[Chorus] — значит сюда попадают строки
        let lyrics = parse_lyrics(&text);
        assert!(lyrics.lines.iter().any(|l| l.text == "First line"));
    }
}
