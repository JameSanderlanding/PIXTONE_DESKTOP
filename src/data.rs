use crate::theme::CustomPreset;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SOURCE_LOCAL: &str = "LOCAL";

pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "m4a", "aac", "flac", "ogg", "opus", "wav", "wma", "aiff", "aif", "alac",
];

pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Приводит текст к виду, пригодному для сравнения: нижний регистр, «ё» → «е».
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        for lower in ch.to_lowercase() {
            out.push(if lower == 'ё' { 'е' } else { lower });
        }
    }
    out
}

/// Схлопывает любые не-буквы и не-цифры (подчёркивания, дефисы, точки и т.п.)
/// в одиночный пробел, чтобы «low_roar» и «low roar» совпадали.
fn squash(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut gap = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            out.push(ch);
        } else {
            gap = true;
        }
    }
    out
}

/// Убирает содержимое круглых скобок (включая вложенные).
/// Незакрытая скобка отбрасывает остаток строки.
pub fn strip_parentheses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                if depth > 0 {
                    depth -= 1;
                } else {
                    out.push(ch);
                }
            }
            _ if depth > 0 => {}
            _ => out.push(ch),
        }
    }
    out
}

fn prepared_core(text: &str) -> String {
    squash(&strip_parentheses(&normalize(text)))
}

fn prepared_full(text: &str) -> String {
    squash(&normalize(text))
}

/// Разобранный поисковый запрос: ищет по «ядру» текста без скобочных уточнений,
/// а если запрос сам состоит только из скобок — по полному тексту.
#[derive(Clone, Debug)]
pub struct SearchQuery {
    pub full: String,
    pub core: String,
}

impl SearchQuery {
    pub fn new(raw: &str) -> Self {
        let raw = raw.trim();
        let full = prepared_full(raw);
        let core = squash(&strip_parentheses(&normalize(raw)));
        Self { full, core }
    }

    pub fn is_empty(&self) -> bool {
        self.full.is_empty()
    }

    pub fn matches_text(&self, text: &str) -> bool {
        if self.full.is_empty() {
            return true;
        }
        if !self.core.is_empty() {
            prepared_core(text).contains(&self.core)
        } else {
            prepared_full(text).contains(&self.full)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Track {
    pub id: i64,
    pub title: String,
    pub custom_title: Option<String>,
    pub artist: String,
    pub custom_artist: Option<String>,
    pub album: String,
    pub genre: String,
    pub file_modified_at: i64,
    pub track_number: i32,
    pub duration_ms: i64,
    pub uri: String,
    pub artwork: Option<String>,
    pub favorite: bool,
    pub source: String,
    pub source_id: Option<String>,
    pub added_at: i64,
    pub file_size: i64,
}

impl Track {
    pub fn effective_title(&self) -> String {
        match self.custom_title.as_deref().map(str::trim) {
            Some(value) if !value.is_empty() => value.to_string(),
            _ => self.title.trim().to_string(),
        }
    }

    pub fn effective_artist(&self) -> String {
        match self.custom_artist.as_deref().map(str::trim) {
            Some(value) if !value.is_empty() => value.to_string(),
            _ => self.artist.trim().to_string(),
        }
    }

    pub fn has_custom_title(&self) -> bool {
        self.custom_title
            .as_deref()
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn has_custom_artist(&self) -> bool {
        self.custom_artist
            .as_deref()
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn is_online(&self) -> bool {
        self.source != SOURCE_LOCAL
    }

    pub fn matches(&self, query: &str) -> bool {
        self.matches_query(&SearchQuery::new(query))
    }

    pub fn matches_query(&self, query: &SearchQuery) -> bool {
        if query.is_empty() {
            return true;
        }
        query.matches_text(&self.title)
            || query.matches_text(&self.effective_title())
            || query.matches_text(&self.artist)
            || query.matches_text(&self.effective_artist())
            || query.matches_text(&self.album)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub cover: Option<String>,
    pub created_at: i64,
    pub track_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TrackSort {
    #[default]
    Title,
    Added,
    Modified,
    TrackNo,
    Playlist,
}

impl TrackSort {
    pub fn code(self) -> &'static str {
        match self {
            TrackSort::Title => "TITLE",
            TrackSort::Added => "ADDED",
            TrackSort::Modified => "MODIFIED",
            TrackSort::TrackNo => "TRACK_NO",
            TrackSort::Playlist => "PLAYLIST",
        }
    }

    pub fn from_code(code: &str) -> Option<TrackSort> {
        match code {
            "TITLE" => Some(TrackSort::Title),
            "ADDED" => Some(TrackSort::Added),
            "MODIFIED" => Some(TrackSort::Modified),
            "TRACK_NO" => Some(TrackSort::TrackNo),
            "PLAYLIST" => Some(TrackSort::Playlist),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TrackSort::Title => "ПО НАЗВАНИЮ",
            TrackSort::Added => "ПО ДАТЕ ДОБАВЛЕНИЯ",
            TrackSort::Modified => "ПО ИЗМЕНЕНИЮ",
            TrackSort::TrackNo => "ПО НОМЕРУ",
            TrackSort::Playlist => "ПОРЯДОК ПЛЕЙЛИСТА",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TrackSorting {
    pub by: TrackSort,
    pub reverse: bool,
}

impl Default for TrackSorting {
    fn default() -> Self {
        Self {
            by: TrackSort::Modified,
            reverse: true,
        }
    }
}

impl TrackSorting {
    pub fn encode(self) -> String {
        format!("{}:{}", self.by.code(), if self.reverse { 1 } else { 0 })
    }

    pub fn decode(raw: Option<&str>, fallback: TrackSorting) -> TrackSorting {
        let Some(raw) = raw else {
            return fallback;
        };
        let mut parts = raw.split(':');
        let Some(by) = parts.next().and_then(TrackSort::from_code) else {
            return fallback;
        };
        TrackSorting {
            by,
            reverse: parts.next() == Some("1"),
        }
    }
}

pub fn sort_tracks(tracks: &mut [Track], sorting: TrackSorting) {
    if sorting.by == TrackSort::Playlist {
        if sorting.reverse {
            tracks.reverse();
        }
        return;
    }
    tracks.sort_by(|a, b| {
        let key = |t: &Track| t.effective_title().to_lowercase();
        match sorting.by {
            TrackSort::Title => key(a).cmp(&key(b)),
            TrackSort::Added => a.added_at.cmp(&b.added_at).then(key(a).cmp(&key(b))),
            TrackSort::Modified => {
                let known_a = if a.file_modified_at > 0 { 0 } else { 1 };
                let known_b = if b.file_modified_at > 0 { 0 } else { 1 };
                known_a
                    .cmp(&known_b)
                    .then(a.file_modified_at.cmp(&b.file_modified_at))
                    .then(key(a).cmp(&key(b)))
            }
            TrackSort::TrackNo => {
                let known_a = if a.track_number > 0 { 0 } else { 1 };
                let known_b = if b.track_number > 0 { 0 } else { 1 };
                known_a
                    .cmp(&known_b)
                    .then(a.track_number.cmp(&b.track_number))
                    .then(key(a).cmp(&key(b)))
            }
            TrackSort::Playlist => std::cmp::Ordering::Equal,
        }
    });
    if sorting.reverse {
        match sorting.by {
            TrackSort::Modified => {
                let mut known: Vec<Track> = tracks
                    .iter()
                    .filter(|t| t.file_modified_at > 0)
                    .cloned()
                    .collect();
                let mut unknown: Vec<Track> = tracks
                    .iter()
                    .filter(|t| t.file_modified_at <= 0)
                    .cloned()
                    .collect();
                known.reverse();
                unknown.reverse();
                known.extend(unknown);
                tracks.clone_from_slice(&known);
            }
            TrackSort::TrackNo => {
                let mut known: Vec<Track> = tracks
                    .iter()
                    .filter(|t| t.track_number > 0)
                    .cloned()
                    .collect();
                let mut unknown: Vec<Track> = tracks
                    .iter()
                    .filter(|t| t.track_number <= 0)
                    .cloned()
                    .collect();
                known.reverse();
                unknown.reverse();
                known.extend(unknown);
                tracks.clone_from_slice(&known);
            }
            _ => tracks.reverse(),
        }
    }
}

pub const ALBUM_UNKNOWN_KEY: &str = "\u{0}no-album";

#[derive(Clone, Debug)]
pub struct Album {
    pub key: String,
    pub name: String,
    pub artist: String,
    pub track_count: usize,
    pub duration_ms: i64,
    pub artwork: Option<String>,
    pub unknown: bool,
}

fn grouping_artist(artist: &str) -> String {
    let trimmed = artist.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_lowercase();
    let mut cut = lower.len();
    for marker in [
        " feat.",
        " feat ",
        " ft.",
        " ft ",
        " featuring ",
        " with ",
        " vs.",
        " vs ",
        ",",
        "/",
    ] {
        if let Some(index) = lower.find(marker) {
            cut = cut.min(index);
        }
    }
    let head = lower[..cut].trim_end_matches(|c: char| {
        matches!(
            c,
            ' ' | '('
                | '['
                | '{'
                | '-'
                | '–'
                | '—'
                | ','
                | ';'
                | '&'
                | '+'
                | '/'
                | '|'
                | ':'
                | '.'
                | '\''
                | '"'
        )
    });
    if head.is_empty() {
        lower
    } else {
        head.to_string()
    }
}

pub fn album_key(track: &Track) -> String {
    let album = track.album.trim();
    if album.is_empty() {
        return ALBUM_UNKNOWN_KEY.to_string();
    }
    format!(
        "{}\u{0}{}",
        album.to_lowercase(),
        grouping_artist(&track.effective_artist())
    )
}

pub fn group_albums(tracks: &[Track]) -> Vec<Album> {
    let mut groups: Vec<(String, Vec<&Track>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for track in tracks {
        let key = album_key(track);
        match index.get(&key) {
            Some(&i) => groups[i].1.push(track),
            None => {
                index.insert(key.clone(), groups.len());
                groups.push((key, vec![track]));
            }
        }
    }
    let mut albums: Vec<Album> = groups
        .into_iter()
        .map(|(key, items)| {
            let unknown = key == ALBUM_UNKNOWN_KEY;
            let first = items[0];
            let mut counts: HashMap<String, (usize, usize)> = HashMap::new();
            for item in &items {
                let artist = grouping_artist(&item.effective_artist());
                let entry = counts.entry(artist).or_insert((0, usize::MAX));
                entry.0 += 1;
                entry.1 = entry.1.min(item.effective_artist().trim().len());
            }
            let winner = counts
                .into_iter()
                .max_by(|a, b| a.1 .0.cmp(&b.1 .0).then(b.1 .1.cmp(&a.1 .1)))
                .map(|(k, _)| k)
                .unwrap_or_default();
            let mut variants: HashMap<String, usize> = HashMap::new();
            for item in &items {
                if grouping_artist(&item.effective_artist()) == winner {
                    *variants
                        .entry(item.effective_artist().trim().to_string())
                        .or_insert(0) += 1;
                }
            }
            let artist = variants
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.len().cmp(&a.0.len())))
                .map(|(k, _)| k)
                .unwrap_or_default();
            Album {
                key,
                name: if unknown {
                    "БЕЗ АЛЬБОМА".into()
                } else {
                    first.album.trim().to_string()
                },
                artist: if unknown {
                    String::new()
                } else if artist.is_empty() {
                    "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ".into()
                } else {
                    artist
                },
                track_count: items.len(),
                duration_ms: items.iter().map(|t| t.duration_ms).sum(),
                artwork: items
                    .iter()
                    .find_map(|t| t.artwork.clone().filter(|a| !a.is_empty())),
                unknown,
            }
        })
        .collect();
    albums.sort_by(|a, b| {
        a.unknown
            .cmp(&b.unknown)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.artist.to_lowercase().cmp(&b.artist.to_lowercase()))
    });
    albums
}

pub fn format_duration(ms: i64) -> String {
    if ms <= 0 {
        return "—".into();
    }
    let total = ms / 1000;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub fn format_total(ms: i64) -> String {
    let total_minutes = ms.max(0) / 60_000;
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    if hours > 0 {
        format!("{hours} ч {minutes:02} мин")
    } else {
        format!("{minutes} мин")
    }
}

/// Шрифты по умолчанию для ролей body / display / brand.
pub const DEFAULT_FONT_BODY: &str = "grotesk";
pub const DEFAULT_FONT_DISPLAY: &str = "doto";
pub const DEFAULT_FONT_BRAND: &str = "doto";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub onboarding_done: bool,
    pub folder_uri: Option<String>,
    pub folder_name: Option<String>,
    pub shuffle: bool,
    pub repeat: String,
    pub volume: f32,
    pub sort_library: Option<String>,
    pub sort_playlist: Option<String>,
    pub sort_favorites: Option<String>,
    pub preset: String,
    pub palette: [u32; 8],
    pub custom_presets: Vec<CustomPreset>,
    pub language: String,
    pub font_body: String,
    pub font_display: String,
    pub font_brand: String,
    pub fx_speed: f32,
    pub fx_eq_preset: String,
    pub fx_eq_bands: Vec<i32>,
    pub fx_bass_enabled: bool,
    pub fx_bass_strength: i32,
    pub fx_reverb_enabled: bool,
    pub fx_reverb_room: i32,
    pub fx_reverb_damp: i32,
    pub fx_reverb_wet: i32,
    pub hidden_albums: Vec<String>,
    pub fullscreen: bool,
    pub online_proxy: String,
    /// Шрифт и размер цитаты для картинки-цитаты.
    pub quote_font: String,
    pub quote_size: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            onboarding_done: false,
            folder_uri: None,
            folder_name: None,
            shuffle: false,
            repeat: "off".into(),
            volume: 0.8,
            sort_library: None,
            sort_playlist: None,
            sort_favorites: None,
            preset: "glyph".into(),
            palette: crate::theme::Palette::default().colors(),
            custom_presets: Vec::new(),
            language: "en".into(),
            font_body: DEFAULT_FONT_BODY.into(),
            font_display: DEFAULT_FONT_DISPLAY.into(),
            font_brand: DEFAULT_FONT_BRAND.into(),
            fx_speed: 1.0,
            fx_eq_preset: "FLAT".into(),
            fx_eq_bands: vec![0; 7],
            fx_bass_enabled: false,
            fx_bass_strength: 300,
            fx_reverb_enabled: false,
            fx_reverb_room: 70,
            fx_reverb_damp: 40,
            fx_reverb_wet: 30,
            hidden_albums: Vec::new(),
            fullscreen: false,
            online_proxy: crate::online::DEFAULT_PROXY.to_string(),
            quote_font: "body".into(),
            quote_size: "M".into(),
        }
    }
}

impl Prefs {
    pub fn load(dir: &Path) -> Self {
        let path = dir.join("prefs.json");
        fs::read_to_string(path)
            .ok()
            .map(|text| text.trim_start_matches('\u{feff}').to_string())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        let path = dir.join("prefs.json");
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, text);
        }
    }
}

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let db = Self { conn };
        db.init().map_err(|e| e.to_string())?;
        Ok(db)
    }

    fn init(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS tracks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL DEFAULT '',
                custom_title TEXT,
                artist TEXT NOT NULL DEFAULT '',
                custom_artist TEXT,
                album TEXT NOT NULL DEFAULT '',
                genre TEXT NOT NULL DEFAULT '',
                duration INTEGER NOT NULL DEFAULT 0,
                uri TEXT NOT NULL UNIQUE,
                artwork TEXT,
                favorite INTEGER NOT NULL DEFAULT 0,
                source TEXT NOT NULL DEFAULT 'LOCAL',
                source_id TEXT,
                added_at INTEGER NOT NULL DEFAULT 0,
                file_size INTEGER NOT NULL DEFAULT 0,
                file_mtime INTEGER NOT NULL DEFAULT 0,
                track_no INTEGER NOT NULL DEFAULT 0,
                played_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_tracks_favorite ON tracks(favorite);
            CREATE TABLE IF NOT EXISTS playlists (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                cover TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS playlist_tracks (
                playlist_id INTEGER NOT NULL,
                track_id INTEGER NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(playlist_id, track_id)
            );
            CREATE TABLE IF NOT EXISTS lyrics (
                track_id INTEGER PRIMARY KEY,
                plain TEXT,
                synced TEXT,
                found INTEGER NOT NULL DEFAULT 0,
                fetched_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS lyric_highlights (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                track_id INTEGER NOT NULL,
                quote_id INTEGER NOT NULL,
                line_index INTEGER NOT NULL,
                text TEXT NOT NULL,
                time_ms INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            PRAGMA user_version = 18;
            ",
        )?;
        let _ = self.conn.execute(
            "ALTER TABLE tracks ADD COLUMN played_at INTEGER NOT NULL DEFAULT 0",
            [],
        );
        Ok(())
    }

    pub fn load_tracks(&self) -> Vec<Track> {
        let mut stmt = match self.conn.prepare(
            "SELECT id, title, custom_title, artist, custom_artist, album, genre, duration,
                    uri, artwork, favorite, source, source_id, added_at, file_size, file_mtime,
                    track_no
             FROM tracks ORDER BY id",
        ) {
            Ok(stmt) => stmt,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |row| {
            Ok(Track {
                id: row.get(0)?,
                title: row.get(1)?,
                custom_title: row.get(2)?,
                artist: row.get(3)?,
                custom_artist: row.get(4)?,
                album: row.get(5)?,
                genre: row.get(6)?,
                duration_ms: row.get(7)?,
                uri: row.get(8)?,
                artwork: row.get(9)?,
                favorite: row.get::<_, i64>(10)? != 0,
                source: row.get(11)?,
                source_id: row.get(12)?,
                added_at: row.get(13)?,
                file_size: row.get(14)?,
                file_modified_at: row.get(15)?,
                track_number: row.get(16)?,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn upsert_scanned(&mut self, items: &[ScannedTrack]) -> (usize, usize) {
        let mut added = 0usize;
        let mut updated = 0usize;
        for item in items {
            let existing: Option<i64> = self
                .conn
                .query_row(
                    "SELECT id FROM tracks WHERE uri = ?1",
                    params![item.uri],
                    |row| row.get(0),
                )
                .optional()
                .unwrap_or(None);
            if existing.is_some() {
                let _ = self.conn.execute(
                    "UPDATE tracks SET title = ?2, artist = ?3, album = ?4, duration = ?5,
                        file_size = ?6, file_mtime = ?7, track_no = ?8,
                        artwork = COALESCE(artwork, ?9), genre = ?10
                     WHERE uri = ?1",
                    params![
                        item.uri,
                        item.title,
                        item.artist,
                        item.album,
                        item.duration_ms,
                        item.file_size,
                        item.file_mtime,
                        item.track_number,
                        item.artwork,
                        item.genre,
                    ],
                );
                updated += 1;
            } else {
                let _ = self.conn.execute(
                    "INSERT INTO tracks (title, artist, album, genre, duration, uri, artwork,
                        favorite, source, added_at, file_size, file_mtime, track_no)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, 'LOCAL', ?8, ?9, ?10, ?11)",
                    params![
                        item.title,
                        item.artist,
                        item.album,
                        item.genre,
                        item.duration_ms,
                        item.uri,
                        item.artwork,
                        item.added_at,
                        item.file_size,
                        item.file_mtime,
                        item.track_number,
                    ],
                );
                added += 1;
            }
        }
        (added, updated)
    }

    pub fn upsert_online(&self, track: &Track) -> Option<i64> {
        let source_id = track.source_id.as_deref()?.trim();
        if source_id.is_empty() || track.uri.trim().is_empty() {
            return None;
        }
        let now = now_millis();
        let existing: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM tracks WHERE source = ?1 AND source_id = ?2",
                params![track.source, source_id],
                |row| row.get(0),
            )
            .optional()
            .ok()
            .flatten();
        if let Some(id) = existing {
            let updated = self.conn.execute(
                "UPDATE tracks SET title = ?2, artist = ?3, album = ?4, duration = ?5,
                    uri = ?6, artwork = ?7, added_at = ?8
                 WHERE id = ?1",
                params![
                    id,
                    track.title,
                    track.artist,
                    track.album,
                    track.duration_ms,
                    track.uri,
                    track.artwork,
                    now,
                ],
            );
            return if updated.is_ok() { Some(id) } else { None };
        }
        let inserted = self.conn.execute(
            "INSERT INTO tracks (title, artist, album, duration, uri, artwork, favorite,
                source, source_id, added_at, played_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0)",
            params![
                track.title,
                track.artist,
                track.album,
                track.duration_ms,
                track.uri,
                track.artwork,
                if track.favorite { 1 } else { 0 },
                track.source,
                source_id,
                now,
            ],
        );
        if inserted.is_ok() {
            Some(self.conn.last_insert_rowid())
        } else {
            None
        }
    }

    pub fn online_history_ids(&self, limit: usize) -> Vec<i64> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id FROM tracks WHERE played_at > 0 AND source != ?1
             ORDER BY played_at DESC LIMIT ?2",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![SOURCE_LOCAL, limit as i64], |row| row.get(0));
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn mark_online_played(&self, id: i64) {
        let _ = self.conn.execute(
            "UPDATE tracks SET played_at = ?2 WHERE id = ?1 AND source != ?3",
            params![id, now_millis(), SOURCE_LOCAL],
        );
    }

    pub fn clear_online_played(&self, id: i64) {
        let _ = self
            .conn
            .execute("UPDATE tracks SET played_at = 0 WHERE id = ?1", params![id]);
    }

    pub fn prune_online(&self, max_age_ms: i64) {
        let cutoff = now_millis() - max_age_ms;
        let _ = self.conn.execute(
            "DELETE FROM tracks WHERE source != ?1 AND favorite = 0 AND played_at = 0
                AND added_at > 0 AND added_at < ?2
                AND id NOT IN (SELECT track_id FROM playlist_tracks)",
            params![SOURCE_LOCAL, cutoff],
        );
    }

    pub fn lyric_quotes(&self, track_id: i64) -> Vec<LyricQuote> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT quote_id, line_index, text, time_ms, created_at FROM lyric_highlights
             WHERE track_id = ?1 ORDER BY line_index ASC, id ASC",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![track_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                QuoteLine {
                    line_index: row.get(1)?,
                    text: row.get(2)?,
                    time_ms: row.get(3)?,
                },
                row.get::<_, i64>(4)?,
            ))
        });
        let Ok(rows) = rows else {
            return Vec::new();
        };
        let mut quotes: Vec<LyricQuote> = Vec::new();
        for row in rows.flatten() {
            let (quote_id, line, created_at) = row;
            match quotes.iter_mut().find(|q| q.id == quote_id) {
                Some(quote) => quote.lines.push(line),
                None => quotes.push(LyricQuote {
                    id: quote_id,
                    lines: vec![line],
                    created_at,
                }),
            }
        }
        quotes
    }

    pub fn add_lyric_quote(&self, track_id: i64, lines: &[QuoteLine]) -> bool {
        if lines.is_empty() {
            return false;
        }
        let Ok(mut stmt) = self
            .conn
            .prepare("SELECT line_index FROM lyric_highlights WHERE track_id = ?1")
        else {
            return false;
        };
        let saved: Vec<i64> = match stmt.query_map(params![track_id], |row| row.get(0)) {
            Ok(rows) => rows.flatten().collect(),
            Err(_) => return false,
        };
        let mut fresh: Vec<&QuoteLine> = lines
            .iter()
            .filter(|line| !line.text.trim().is_empty() && !saved.contains(&line.line_index))
            .collect();
        fresh.sort_by_key(|line| line.line_index);
        fresh.dedup_by_key(|line| line.line_index);
        if fresh.is_empty() {
            return false;
        }
        let quote_id: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(quote_id), 0) + 1 FROM lyric_highlights",
                [],
                |row| row.get(0),
            )
            .unwrap_or(1);
        let now = now_millis();
        let mut inserted = false;
        for line in fresh {
            inserted |= self
                .conn
                .execute(
                    "INSERT INTO lyric_highlights
                        (track_id, quote_id, line_index, text, time_ms, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        track_id,
                        quote_id,
                        line.line_index,
                        line.text,
                        line.time_ms,
                        now
                    ],
                )
                .is_ok();
        }
        inserted
    }

    pub fn delete_lyric_quote(&self, track_id: i64, quote_id: i64) {
        let _ = self.conn.execute(
            "DELETE FROM lyric_highlights WHERE track_id = ?1 AND quote_id = ?2",
            params![track_id, quote_id],
        );
    }

    pub fn delete_lyric_highlights(&self, track_id: i64, line_indices: &[i64]) {
        for index in line_indices {
            let _ = self.conn.execute(
                "DELETE FROM lyric_highlights WHERE track_id = ?1 AND line_index = ?2",
                params![track_id, index],
            );
        }
    }

    pub fn set_favorite(&self, id: i64, favorite: bool) {
        let _ = self.conn.execute(
            "UPDATE tracks SET favorite = ?2 WHERE id = ?1",
            params![id, if favorite { 1 } else { 0 }],
        );
    }

    pub fn set_custom(&self, id: i64, title: Option<String>, artist: Option<String>) {
        let clean = |v: Option<String>| -> Option<String> {
            v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        };
        let _ = self.conn.execute(
            "UPDATE tracks SET custom_title = ?2, custom_artist = ?3 WHERE id = ?1",
            params![id, clean(title), clean(artist)],
        );
    }

    pub fn set_artwork(&self, id: i64, artwork: Option<String>) {
        let _ = self.conn.execute(
            "UPDATE tracks SET artwork = ?2 WHERE id = ?1",
            params![id, artwork],
        );
    }

    pub fn cached_lyrics(&self, track_id: i64) -> Option<Lyrics> {
        let (plain, synced, found): (Option<String>, Option<String>, i64) = self
            .conn
            .query_row(
                "SELECT plain, synced, found FROM lyrics WHERE track_id = ?1",
                params![track_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .ok()
            .flatten()?;
        if found == 0 {
            return None;
        }
        let parsed: Vec<LyricLine> = synced
            .as_deref()
            .and_then(|json| serde_json::from_str(json).ok())
            .unwrap_or_default();
        if !parsed.is_empty() {
            return Some(Lyrics {
                lines: parsed,
                synced: true,
            });
        }
        let plain = plain?;
        if plain.trim().is_empty() {
            return None;
        }
        let lyrics = parse_lyrics(&plain);
        if lyrics.lines.is_empty() {
            None
        } else {
            Some(lyrics)
        }
    }

    pub fn save_lyrics(&self, track_id: i64, lyrics: Option<&Lyrics>) {
        let synced = lyrics.as_ref().and_then(|lyrics| {
            if lyrics.synced {
                serde_json::to_string(&lyrics.lines).ok()
            } else {
                None
            }
        });
        let plain = lyrics.map(|lyrics| {
            lyrics
                .lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        });
        let found = if lyrics.is_some() { 1 } else { 0 };
        let _ = self.conn.execute(
            "INSERT INTO lyrics (track_id, plain, synced, found, fetched_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(track_id) DO UPDATE SET
                plain = excluded.plain, synced = excluded.synced,
                found = excluded.found, fetched_at = excluded.fetched_at",
            params![track_id, plain, synced, found, now_millis()],
        );
    }

    pub fn delete_tracks(&mut self, ids: &[i64]) {
        let _ = self.conn.execute_batch("BEGIN");
        for id in ids {
            let _ = self.conn.execute(
                "DELETE FROM playlist_tracks WHERE track_id = ?1",
                params![id],
            );
            let _ = self.conn.execute(
                "DELETE FROM lyric_highlights WHERE track_id = ?1",
                params![id],
            );
            let _ = self
                .conn
                .execute("DELETE FROM lyrics WHERE track_id = ?1", params![id]);
            let _ = self
                .conn
                .execute("DELETE FROM tracks WHERE id = ?1", params![id]);
        }
        let _ = self.conn.execute_batch("COMMIT");
    }

    pub fn playlists(&self) -> Vec<Playlist> {
        let mut stmt = match self.conn.prepare(
            "SELECT p.id, p.name, p.description, p.cover, p.created_at,
                    (SELECT COUNT(*) FROM playlist_tracks pt WHERE pt.playlist_id = p.id)
             FROM playlists p ORDER BY p.id",
        ) {
            Ok(stmt) => stmt,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], |row| {
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                cover: row.get(3)?,
                created_at: row.get(4)?,
                track_count: row.get::<_, i64>(5)? as usize,
            })
        });
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn create_playlist(&self, name: &str, description: &str) -> i64 {
        let _ = self.conn.execute(
            "INSERT INTO playlists (name, description, cover, created_at) VALUES (?1, ?2, NULL, ?3)",
            params![name, description, now_millis()],
        );
        self.conn.last_insert_rowid()
    }

    pub fn update_playlist(&self, id: i64, name: &str, description: &str, cover: Option<&str>) {
        let _ = self.conn.execute(
            "UPDATE playlists SET name = ?2, description = ?3, cover = ?4 WHERE id = ?1",
            params![id, name, description, cover],
        );
    }

    pub fn delete_playlist(&self, id: i64) {
        let _ = self.conn.execute(
            "DELETE FROM playlist_tracks WHERE playlist_id = ?1",
            params![id],
        );
        let _ = self
            .conn
            .execute("DELETE FROM playlists WHERE id = ?1", params![id]);
    }

    pub fn playlist_track_ids(&self, id: i64) -> Vec<i64> {
        let mut stmt = match self.conn.prepare(
            "SELECT track_id FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position, rowid",
        ) {
            Ok(stmt) => stmt,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![id], |row| row.get(0));
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn add_to_playlist(&self, playlist_id: i64, track_id: i64) -> bool {
        let exists: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM playlist_tracks WHERE playlist_id = ?1 AND track_id = ?2",
                params![playlist_id, track_id],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if exists > 0 {
            return false;
        }
        let position: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_tracks WHERE playlist_id = ?1",
                params![playlist_id],
                |row| row.get(0),
            )
            .unwrap_or(0);
        let _ = self.conn.execute(
            "INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
            params![playlist_id, track_id, position],
        );
        true
    }

    pub fn remove_from_playlist(&self, playlist_id: i64, track_id: i64) {
        let _ = self.conn.execute(
            "DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND track_id = ?2",
            params![playlist_id, track_id],
        );
    }
}

#[derive(Clone, Debug)]
pub struct ScannedTrack {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub duration_ms: i64,
    pub uri: String,
    pub artwork: Option<String>,
    pub added_at: i64,
    pub file_size: i64,
    pub file_mtime: i64,
    pub track_number: i32,
}

fn file_mtime(path: &Path) -> i64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn hash_name(path: &Path, mtime: i64) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);
    mtime.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn save_picture(data: &[u8], path: &Path, mtime: i64, art_dir: &Path) -> Option<String> {
    if data.is_empty() {
        return None;
    }
    let extension = if data.starts_with(b"\x89PNG") {
        "png"
    } else if data.starts_with(b"\xFF\xD8") {
        "jpg"
    } else if data.starts_with(b"GIF8") {
        "gif"
    } else if data.starts_with(b"RIFF") && data.len() > 12 && &data[8..12] == b"WEBP" {
        "webp"
    } else {
        "jpg"
    };
    let _ = fs::create_dir_all(art_dir);
    let target = art_dir.join(format!("embedded_{}.{}", hash_name(path, mtime), extension));
    if !target.exists() {
        fs::write(&target, data).ok()?;
    }
    Some(target.to_string_lossy().to_string())
}

pub fn read_scanned(path: &Path, art_dir: &Path) -> ScannedTrack {
    let metadata = fs::metadata(path).ok();
    let mtime = file_mtime(path);
    let mut title = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Без названия".into());
    let mut artist = String::new();
    let mut album = String::new();
    let mut genre = String::new();
    let mut track_number = 0i32;
    let mut duration_ms = 0i64;
    let mut artwork = None;

    if let Ok(tagged) = lofty::read_from_path(path) {
        use lofty::file::{AudioFile, TaggedFileExt};
        duration_ms = tagged.properties().duration().as_millis() as i64;
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.tags().first()) {
            use lofty::tag::Accessor;
            if let Some(value) = tag.title() {
                let value = value.trim();
                if !value.is_empty() {
                    title = value.to_string();
                }
            }
            if let Some(value) = tag.artist() {
                artist = value.trim().to_string();
            }
            if let Some(value) = tag.album() {
                album = value.trim().to_string();
            }
            if let Some(value) = tag.genre() {
                genre = value.trim().to_string();
            }
            track_number = tag.track().unwrap_or(0) as i32;
            if let Some(picture) = tag.pictures().first() {
                artwork = save_picture(picture.data(), path, mtime, art_dir);
            }
        }
    }

    ScannedTrack {
        title,
        artist,
        album,
        genre,
        duration_ms,
        uri: path.to_string_lossy().to_string(),
        artwork,
        added_at: now_millis(),
        file_size: metadata.as_ref().map(|m| m.len() as i64).unwrap_or(0),
        file_mtime: mtime,
        track_number,
    }
}

#[derive(Clone, Debug)]
pub enum ScanMsg {
    Progress(usize, String),
    Done(Vec<ScannedTrack>),
    Failed(String),
}

pub fn scan_folder(root: PathBuf, art_dir: PathBuf, sender: std::sync::mpsc::Sender<ScanMsg>) {
    let mut files: Vec<PathBuf> = walkdir::WalkDir::new(&root)
        .follow_links(true)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|path| is_audio(path))
        .collect();
    files.sort();
    let total = files.len();
    let mut result = Vec::with_capacity(total);
    for (index, path) in files.iter().enumerate() {
        if sender
            .send(ScanMsg::Progress(index, path.to_string_lossy().to_string()))
            .is_err()
        {
            return;
        }
        result.push(read_scanned(path, &art_dir));
    }
    let _ = sender.send(ScanMsg::Progress(total, String::new()));
    let _ = sender.send(ScanMsg::Done(result));
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LyricLine {
    pub time_ms: i64,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Lyrics {
    pub lines: Vec<LyricLine>,
    pub synced: bool,
}

#[derive(Clone, Debug, Default)]
pub struct QuoteLine {
    pub line_index: i64,
    pub text: String,
    pub time_ms: i64,
}

#[derive(Clone, Debug, Default)]
pub struct LyricQuote {
    pub id: i64,
    pub lines: Vec<QuoteLine>,
    pub created_at: i64,
}

impl LyricQuote {
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn time_ms(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| line.time_ms)
            .filter(|time| *time > 0)
            .min()
            .unwrap_or(0)
    }

    pub fn first_line_index(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| line.line_index)
            .min()
            .unwrap_or(-1)
    }
}

pub fn load_lyrics(audio_path: &Path) -> Option<Lyrics> {
    let stem = audio_path.file_stem()?.to_string_lossy().to_string();
    let parent = audio_path.parent()?;
    let mut candidates = Vec::new();
    for ext in ["lrc", "LRC", "txt", "TXT"] {
        candidates.push(parent.join(format!("{stem}.{ext}")));
    }
    let file = candidates.into_iter().find(|p| p.exists())?;
    let text = fs::read_to_string(&file).ok()?;
    let lyrics = parse_lyrics(&text);
    if lyrics.lines.is_empty() {
        None
    } else {
        Some(lyrics)
    }
}

pub fn parse_lyrics(text: &str) -> Lyrics {
    let mut lines = Vec::new();
    let mut synced = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut rest = line;
        let mut times = Vec::new();
        loop {
            if !rest.starts_with('[') {
                break;
            }
            let Some(end) = rest.find(']') else {
                break;
            };
            let token = &rest[1..end];
            if let Some(ms) = parse_timestamp(token) {
                times.push(ms);
                rest = rest[end + 1..].trim_start();
            } else {
                break;
            }
        }
        if times.is_empty() {
            if line.starts_with('[') {
                continue;
            }
            if !line.is_empty() {
                lines.push(LyricLine {
                    time_ms: -1,
                    text: line.to_string(),
                });
            }
        } else {
            synced = true;
            for time in times {
                lines.push(LyricLine {
                    time_ms: time,
                    text: rest.trim().to_string(),
                });
            }
        }
    }
    if synced {
        lines.sort_by_key(|l| l.time_ms);
    }
    Lyrics { lines, synced }
}

fn parse_timestamp(token: &str) -> Option<i64> {
    let mut parts = token.split(':');
    let minutes: i64 = parts.next()?.trim().parse().ok()?;
    let seconds_raw = parts.next()?.trim();
    let seconds: f64 = seconds_raw.replace(',', ".").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(minutes * 60_000 + (seconds * 1000.0) as i64)
}

pub fn copy_cover(source: &Path, art_dir: &Path) -> Option<String> {
    let bytes = fs::read(source).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let extension = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "jpg".into());
    let _ = fs::create_dir_all(art_dir);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    let target = art_dir.join(format!("custom_{:016x}.{}", hasher.finish(), extension));
    fs::write(&target, bytes).ok()?;
    Some(target.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(title: &str, query: &str) -> bool {
        SearchQuery::new(query).matches_text(title)
    }

    #[test]
    fn ignores_parentheses_in_title() {
        assert!(hit(
            "feelslikeimfallinginlove (Single Version) (Single Version)",
            "feelslikeimfallinginlove"
        ));
        assert!(hit("WE PRAY (Jasleen Royal Version)", "we pray"));
        assert!(hit(
            "On The Beach (from DEATH STRANDING 2: ON THE BEACH)",
            "on the beach"
        ));
        // текст из скобок не мешает, но и не требуется
        assert!(!hit("feelslikeimfallinginlove (Single Version)", "jasleen"));
    }

    #[test]
    fn matches_inside_parentheses_when_query_is_parenthesised() {
        assert!(hit(
            "On The Beach (from DEATH STRANDING 2)",
            "(death stranding)"
        ));
        assert!(hit("Song (Live)", "(live)"));
    }

    #[test]
    fn ignores_underscores_and_punctuation() {
        assert!(hit(
            "low_roar_-_Ill_Keep_Coming_A_Hideo_Kojima_game",
            "low roar"
        ));
        assert!(hit(
            "Linkin_Park_-_A_Place_for_My_Head",
            "linkin park a place"
        ));
        assert!(hit(
            "Sematary, Ghost Mountain - GLOOMROOM",
            "sematary ghost mountain"
        ));
        assert!(hit("low_roar", "low roar"));
        assert!(hit("low roar", "low_roar"));
    }

    #[test]
    fn parentheses_are_ignored_together_with_underscores() {
        assert!(hit("Song_Title_(Official_Video)", "song title"));
        assert!(hit("Song_Title_(Official_Video)", "official video") == false);
    }

    #[test]
    fn empty_query_matches_everything() {
        assert!(hit("Anything", ""));
        assert!(hit("Anything", "   "));
    }
}
