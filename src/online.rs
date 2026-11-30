use crate::data::Track;
use base64::Engine;
use des::cipher::generic_array::GenericArray;
use des::cipher::{BlockDecrypt, KeyInit};
use des::Des;
use once_cell::sync::Lazy;
use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

pub const SOURCE_JIOSAAVN: &str = "JIOSAAVN";
pub const DEFAULT_PROXY: &str = "https://nextjs-proxy-gamma.vercel.app/api/proxy";
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14) PIXTONE";
const API: &str = "https://www.jiosaavn.com/api.php";
const DES_KEY: &[u8; 8] = b"38346591";
const SEARCH_LIMIT: usize = 30;

static AGENT: Lazy<ureq::Agent> = Lazy::new(|| {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(12))
        .timeout_read(Duration::from_secs(25))
        .timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()
});

#[derive(Clone, Debug, Default)]
pub struct OnlineTrack {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_url: Option<String>,
    pub duration_ms: i64,
    pub stream_url: Option<String>,
}

impl OnlineTrack {
    pub fn subtitle(&self) -> String {
        [self.artist.as_str(), self.album.as_str()]
            .iter()
            .filter(|part| !part.trim().is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn to_track(&self) -> Track {
        Track {
            title: self.title.clone(),
            artist: self.artist.clone(),
            album: self.album.clone(),
            duration_ms: self.duration_ms,
            uri: self.stream_url.clone().unwrap_or_default(),
            artwork: self.cover_url.clone(),
            source: SOURCE_JIOSAAVN.to_string(),
            source_id: Some(self.id.clone()),
            added_at: crate::data::now_millis(),
            ..Track::default()
        }
    }
}

pub fn search(query: &str, proxy: &str) -> Result<Vec<OnlineTrack>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let target = format!(
        "{API}?__call=search.getResults&q={}&ctx=web6dot0&api_version=4&_format=json&_marker=0&n={SEARCH_LIMIT}",
        percent_encode(trimmed)
    );
    let body = fetch_text(&target, proxy)?;
    Ok(parse_songs(&body, SEARCH_LIMIT))
}

fn fetch_text(target: &str, proxy: &str) -> Result<String, String> {
    let proxy = proxy.trim();
    if proxy.is_empty() {
        return AGENT
            .get(target)
            .call()
            .map_err(|e| e.to_string())?
            .into_string()
            .map_err(|e| e.to_string());
    }
    let envelope = serde_json::json!({
        "url": target,
        "method": "GET",
        "headers": { "User-Agent": USER_AGENT },
    });
    let response = AGENT
        .post(proxy)
        .set("Content-Type", "application/json; charset=utf-8")
        .send_string(&envelope.to_string())
        .map_err(|e| e.to_string())?;
    let payload = response.into_string().map_err(|e| e.to_string())?;
    let root: Value = serde_json::from_str(&payload)
        .map_err(|_| "Каталог вернул непонятный ответ".to_string())?;
    let status = root.get("status").and_then(Value::as_i64).unwrap_or(0);
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    let body = root
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if body.trim().is_empty() {
        return Err("Каталог вернул пустой ответ".to_string());
    }
    Ok(body)
}

fn parse_songs(json: &str, limit: usize) -> Vec<OnlineTrack> {
    let Ok(root) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let Some(results) = root.get("results").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut tracks = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for song in results {
        if tracks.len() >= limit {
            break;
        }
        let id = song
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();
        let title = decode_entities(
            song.get("title")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .trim()
        .to_string();
        if id.is_empty() || title.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let info = song.get("more_info");
        let album = decode_entities(&string_of(info.and_then(|v| v.get("album"))))
            .trim()
            .to_string();
        let subtitle = decode_entities(
            song.get("subtitle")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        );
        let artist = {
            let from_subtitle = artist_from_subtitle(&subtitle, &album);
            if from_subtitle.is_empty() {
                primary_artists(info)
            } else {
                from_subtitle
            }
        };
        let encrypted = string_of(info.and_then(|v| v.get("encrypted_media_url")));
        let stream = if encrypted.trim().is_empty() {
            None
        } else {
            decrypt(&encrypted).map(|url| quality_url(&url))
        };
        let duration = info
            .and_then(|v| v.get("duration"))
            .and_then(|v| v.as_str())
            .and_then(|v| v.trim().parse::<i64>().ok())
            .filter(|v| *v > 0)
            .map(|v| v * 1000)
            .unwrap_or(0);
        tracks.push(OnlineTrack {
            id,
            title,
            artist,
            album,
            cover_url: cover_url(song.get("image").and_then(Value::as_str)),
            duration_ms: duration,
            stream_url: stream,
        });
    }
    tracks
}

fn string_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

fn artist_from_subtitle(subtitle: &str, album: &str) -> String {
    let subtitle = subtitle.trim();
    if !album.is_empty() {
        let suffix = format!(" - {album}");
        if let Some(rest) = subtitle.strip_suffix(&suffix) {
            return rest.trim().to_string();
        }
    }
    match subtitle.rsplit_once(" - ") {
        Some((head, _)) => head.trim().to_string(),
        None => String::new(),
    }
}

fn primary_artists(info: Option<&Value>) -> String {
    let Some(array) = info
        .and_then(|v| v.get("artistMap"))
        .and_then(|v| v.get("primary_artists"))
        .and_then(Value::as_array)
    else {
        return String::new();
    };
    let mut names = Vec::new();
    for artist in array {
        let name = decode_entities(
            artist
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .trim()
        .to_string();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(", ")
}

pub fn decrypt(encrypted: &str) -> Option<String> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encrypted.trim())
        .ok()?;
    if data.is_empty() {
        return None;
    }
    let cipher = Des::new_from_slice(DES_KEY).ok()?;
    let mut output = Vec::with_capacity(data.len());
    for chunk in data.chunks(8) {
        if chunk.len() < 8 {
            return None;
        }
        let mut block = GenericArray::clone_from_slice(chunk);
        cipher.decrypt_block(&mut block);
        output.extend_from_slice(&block);
    }
    if let Some(&pad) = output.last() {
        let pad = pad as usize;
        if (1..=8).contains(&pad) && output.len() >= pad {
            output.truncate(output.len() - pad);
        }
    }
    let url = String::from_utf8(output)
        .ok()?
        .trim_end_matches('\u{0}')
        .trim()
        .to_string();
    if url.starts_with("http") {
        Some(url)
    } else {
        None
    }
}

fn quality_url(url: &str) -> String {
    for (suffix, ext) in [
        ("_12.mp4", "mp4"),
        ("_48.mp4", "mp4"),
        ("_96.mp4", "mp4"),
        ("_160.mp4", "mp4"),
        ("_12.m4a", "m4a"),
        ("_48.m4a", "m4a"),
        ("_96.m4a", "m4a"),
        ("_160.m4a", "m4a"),
    ] {
        if let Some(base) = url.strip_suffix(suffix) {
            return format!("{base}_320.{ext}");
        }
    }
    url.to_string()
}

fn cover_url(raw: Option<&str>) -> Option<String> {
    let url = raw.unwrap_or_default().trim();
    if url.is_empty() {
        return None;
    }
    Some(url.replace("-150x150.", "-500x500."))
}

fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub(crate) fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        let entity = &after[..end];
        let decoded = entity_char(entity);
        match decoded {
            Some(ch) => {
                out.push(ch);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity_char(entity: &str) -> Option<char> {
    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        return u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
    }
    if let Some(dec) = entity.strip_prefix('#') {
        return dec.parse::<u32>().ok().and_then(char::from_u32);
    }
    match entity.to_ascii_lowercase().as_str() {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        _ => None,
    }
}

pub fn audio_extension(url: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    let ext = path
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "m4a" | "mp4" | "mp3" | "aac" | "ogg" | "opus" | "flac" | "wav" => ext,
        _ => "m4a".to_string(),
    }
}

pub fn download_audio(url: &str, path: &Path) -> Result<(), String> {
    let response = AGENT.get(url).call().map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut reader = response.into_reader();
    std::io::copy(&mut reader, &mut file).map_err(|e| e.to_string())?;
    let size = file.metadata().map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        let _ = std::fs::remove_file(path);
        return Err("Пустой ответ".to_string());
    }
    Ok(())
}

pub fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let response = AGENT.get(url).call().map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    response
        .into_reader()
        .take(20 * 1024 * 1024)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.is_empty() {
        return Err("Пустой ответ".to_string());
    }
    Ok(data)
}

pub fn url_hash(url: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut hasher);
    hasher.finish()
}

pub fn is_remote(path: &str) -> bool {
    path.starts_with("http://") || path.starts_with("https://")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entities_decode() {
        assert_eq!(decode_entities("A &amp; B &#65; &#x42;"), "A & B A B");
    }

    #[test]
    fn quality_upgrade() {
        assert_eq!(
            quality_url("https://aac.saavncdn.com/1/abc_96.mp4"),
            "https://aac.saavncdn.com/1/abc_320.mp4"
        );
    }

    #[test]
    fn artist_from_subtitle_album_suffix() {
        assert_eq!(artist_from_subtitle("Singer - Album", "Album"), "Singer");
    }

    #[test]
    fn des_sample_decrypts_to_url() {
        let encrypted = "ID2ieOjCrwfgWvL5sXl4B1ImC5QfbsDyyJFHsUeWwDmFkhUgnpi/o/w0rtNFN28481cfPhW99rX7vA86Dw2PChw7tS9a8Gtq";
        let url = decrypt(encrypted).expect("decrypt");
        println!("decrypted: {url}");
        assert!(url.starts_with("https://"));
        assert!(url.contains("_96.") || url.contains("_320."));
    }
}
