//! Поисковые ключи и оценка релевантности — порт мобильной PIXTONE
//! (`QueryText.kt`): чистка текста, варианты запроса с транслитерацией
//! и сравнение найденного результата с искомым.

use std::collections::HashSet;

const TITLE_WEIGHT: i32 = 3;
const ARTIST_WEIGHT: i32 = 2;

pub const UNKNOWN_ARTIST: &str = "Неизвестный исполнитель";

/// Убирает уточнения в скобках и служебные хвосты, схлопывает пробелы.
/// Если после чистки ничего не осталось — возвращает исходный текст (схлопнутый).
pub fn clean_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut depth = 0usize;
    let chars: Vec<char> = raw.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        // Скобки: (), [], （）, 【】
        let open = matches!(ch, '(' | '[' | '（' | '【');
        let close = matches!(ch, ')' | ']' | '）' | '】');
        if open {
            depth += 1;
            index += 1;
            continue;
        }
        if close {
            if depth > 0 {
                depth -= 1;
            }
            index += 1;
            // «(hitmo.net)1» — цифры сразу после закрывающей скобки это нумерация файла.
            while index < chars.len() && chars[index].is_ascii_digit() {
                index += 1;
            }
            continue;
        }
        if depth > 0 {
            index += 1;
            continue;
        }
        out.push(ch);
        index += 1;
    }
    // Остатки «мусорных» доменов вроде «(hitmo.net)1» → «hitmo.net1» → чистим их.
    let cleaned = strip_domain_noise(&out);
    let mut cleaned = collapse_spaces(&cleaned);
    if let Some(cut) = strip_trailing_noise(&cleaned) {
        cleaned = cut;
    }
    if cleaned.is_empty() {
        collapse_spaces(raw)
    } else {
        cleaned
    }
}

/// Убирает из строки следы доменов скачивания: `hitmo.net`, `skysound7.net`, `zaycev.net` и т.п.
fn strip_domain_noise(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for token in text.split_whitespace() {
        // Ищем «что-то.xx» или «что-то.xxN» в конце токена.
        let cleaned = if let Some(dot) = token.rfind('.') {
            let tail = &token[dot + 1..];
            let tld: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect::<String>()
                .to_lowercase();
            let known = matches!(
                tld.as_str(),
                "net" | "com" | "ru" | "org" | "me" | "fm" | "info" | "cc" | "io" | "top"
            );
            if known && tld.len() >= 2 {
                // Отрезаем домен вместе с цифрами-нумерацией сразу после него.
                token[..dot].to_string()
            } else {
                token.to_string()
            }
        } else {
            token.to_string()
        };
        if !cleaned.trim().is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(cleaned.trim());
        }
    }
    out
}

/// Отрезает хвост `- remaster(ed)|official…|lyrics|audio|video|mv|clip`
/// только если он стоит в самом конце строки.
fn strip_trailing_noise(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let bytes = lower.as_bytes();
    let mut cut: Option<usize> = None;
    let mut index = 0usize;
    // Ищем все « - », но применяем только последний, у которого хвост — шум.
    while index < bytes.len() {
        if bytes[index] == b'-'
            && index > 0
            && bytes[index - 1] == b' '
            && index + 1 < bytes.len()
            && bytes[index + 1] == b' '
        {
            let tail = lower[index + 2..].trim();
            if is_noise_tail(tail) {
                cut = Some(index);
            }
        }
        index += 1;
    }
    let cut = cut?;
    let trimmed = text[..cut].trim_end();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn is_noise_tail(tail: &str) -> bool {
    let tail = tail.trim();
    if tail.is_empty() {
        return false;
    }
    if tail == "remaster" || tail == "remastered" || tail == "lyric" || tail == "lyrics" {
        return true;
    }
    matches!(
        tail,
        "audio"
            | "video"
            | "mv"
            | "clip"
            | "official audio"
            | "official video"
            | "official music video"
    ) || tail.starts_with("official")
}

fn collapse_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut gap = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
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

/// Название для запроса: без скобок и без подчёркиваний.
pub fn clean_title_for_search(raw: &str) -> String {
    collapse_spaces(&clean_text(raw).replace('_', ""))
}

/// Исполнитель для запроса: скобки убираются, подчёркивания → пробелы.
pub fn clean_artist_for_search(raw: &str) -> String {
    clean_text(&raw.replace('_', " "))
}

/// Приводит часть пары к виду запроса: убирает скобки/домены/подчёркивания.
fn polish_pair(artist: &str, title: &str) -> (String, String) {
    (
        clean_artist_for_search(artist),
        collapse_spaces(&clean_text(title).replace('_', " ")),
    )
}

/// Исполнитель без разделителей списка: «LUVU, SALUKI» → «LUVU SALUKI».
fn plain_artist(artist: &str) -> String {
    collapse_spaces(&artist.replace([',', '&', '/', '+'], " "))
}

/// Префиксы названия, склеенного подчёркиваниями:
/// «low_roar_-_Ill_Keep_Coming_A_Hideo_...» → [("low roar", "Ill"),
/// ("low roar", "Ill Keep"), ("low roar", "Ill Keep Coming"), …].
fn underscore_prefix_pairs(title: &str) -> Vec<(String, String)> {
    let groups: Vec<&str> = title.split('_').map(str::trim).collect();
    if groups.len() < 4 {
        return Vec::new();
    }
    // Разделитель «-» отдельной группой задаёт границу «исполнитель / название».
    let Some(split) = groups
        .iter()
        .position(|g| !g.is_empty() && g.chars().all(|c| matches!(c, '-' | '–' | '—' | '|')))
    else {
        return Vec::new();
    };
    let artist = groups[..split].join(" ");
    let rest: Vec<&str> = groups[split + 1..]
        .iter()
        .copied()
        .filter(|g| !g.is_empty())
        .collect();
    if artist.trim().is_empty() || rest.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for take in 1..=rest.len().min(4) {
        let title = rest[..take].join(" ");
        if !title.trim().is_empty() {
            out.push((artist.clone(), title));
        }
    }
    out
}

fn has_latin(value: &str) -> bool {
    value.chars().any(|c| c.is_ascii_alphabetic())
}

fn has_cyrillic(value: &str) -> bool {
    value
        .chars()
        .any(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'))
}

/// Транслитерация латиницы в кириллицу (для русских треков с латинскими тегами).
fn transliterate_to_cyrillic(value: &str) -> String {
    let lower = value.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut out = String::with_capacity(lower.len());
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        let mut consumed = 0usize;
        if ch.is_ascii_lowercase() {
            for length in (1..=4).rev() {
                if index + length > chars.len() {
                    continue;
                }
                let chunk: String = chars[index..index + length].iter().collect();
                let russian = if chunk == "c" {
                    if index + 1 < chars.len() && "eiy".contains(chars[index + 1]) {
                        Some("ц")
                    } else {
                        Some("к")
                    }
                } else {
                    translit(&chunk)
                };
                if let Some(russian) = russian {
                    out.push_str(russian);
                    consumed = length;
                    break;
                }
            }
        }
        if consumed == 0 {
            out.push(ch);
            consumed = 1;
        }
        index += consumed;
    }
    let joined = collapse_spaces(&out);
    let mut chars = joined.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => joined,
    }
}

fn translit(chunk: &str) -> Option<&'static str> {
    Some(match chunk {
        "shch" => "щ",
        "sch" => "щ",
        "tch" => "ч",
        "dzh" => "дж",
        "zh" => "ж",
        "kh" => "х",
        "sh" => "ш",
        "ch" => "ч",
        "ts" => "ц",
        "ya" => "я",
        "yu" => "ю",
        "yo" => "ё",
        "ye" => "е",
        "ja" => "я",
        "ju" => "ю",
        "ph" => "ф",
        "th" => "т",
        "ck" => "к",
        "qu" => "к",
        "oo" => "у",
        "ee" => "и",
        "a" => "а",
        "b" => "б",
        "d" => "д",
        "e" => "е",
        "f" => "ф",
        "g" => "г",
        "h" => "х",
        "i" => "и",
        "j" => "дж",
        "k" => "к",
        "l" => "л",
        "m" => "м",
        "n" => "н",
        "o" => "о",
        "p" => "п",
        "q" => "к",
        "r" => "р",
        "s" => "с",
        "t" => "т",
        "u" => "у",
        "v" => "в",
        "w" => "в",
        "x" => "кс",
        "y" => "й",
        "z" => "з",
        _ => return None,
    })
}

/// Разбивает «Исполнитель - Название» по разделителю с пробелами.
pub fn split_artist_title(value: &str) -> Option<(String, String)> {
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if !chars[index].is_whitespace() {
            index += 1;
            continue;
        }
        // Разделитель после пробелов: « - », « – », « — », « | »
        let mut sep = index;
        while sep < chars.len() && chars[sep].is_whitespace() {
            sep += 1;
        }
        if sep < chars.len() && matches!(chars[sep], '-' | '–' | '—' | '|') {
            let mut after = sep + 1;
            while after < chars.len() && chars[after].is_whitespace() {
                after += 1;
            }
            let left: String = chars[..index].iter().collect();
            let right: String = chars[after..].iter().collect();
            let left = left.trim().to_string();
            let right = right.trim().to_string();
            if !left.is_empty() && !right.is_empty() {
                return Some((left, right));
            }
        }
        index += 1;
    }
    // Фолбэк: дефис без пробелов, когда одна из сторон многословная
    // («Linkin Park-Given Up», «Daft Punk-Get Lucky»). «Spider-Man» не трогаем.
    if let Some(pair) = split_bare_hyphen(value) {
        return Some(pair);
    }
    // Фолбэк: подчёркивания как разделитель («low_roar_-_Title», «Artist_Title»).
    split_on_underscores(value)
}

/// «Linkin Park-Given Up» → ("Linkin Park", "Given Up").
fn split_bare_hyphen(value: &str) -> Option<(String, String)> {
    let chars: Vec<char> = value.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        if *ch != '-' || index == 0 || index + 1 >= chars.len() {
            continue;
        }
        let left: String = chars[..index].iter().collect();
        let right: String = chars[index + 1..].iter().collect();
        let left = left.trim().to_string();
        let right = right.trim().to_string();
        if left.is_empty() || right.is_empty() {
            continue;
        }
        // Одна из сторон должна быть многословной, иначе рискуем разрезать
        // настоящее слово с дефисом («Spider-Man», «Nu-Metal»).
        if !left.contains(' ') && !right.contains(' ') {
            continue;
        }
        let alphabetic = |s: &str| s.chars().filter(|c| c.is_alphabetic()).count();
        if alphabetic(&left) < 2 || alphabetic(&right) < 2 {
            continue;
        }
        return Some((left, right));
    }
    None
}

/// «low_roar_-_Ill_Keep_Coming» → ("low roar", "Ill Keep Coming").
fn split_on_underscores(value: &str) -> Option<(String, String)> {
    let bytes = value.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'_' {
            // Группа разделителей: «_», «__», «_-_».
            let start = index;
            while index < bytes.len() && (bytes[index] == b'_' || bytes[index] == b'-') {
                index += 1;
            }
            let group_len = index - start;
            let left = &value[..start];
            let right = &value[index..];
            // Одиночное «low_roar» — это часть имени, а не разделитель.
            if group_len >= 2 && !left.trim().is_empty() && !right.trim().is_empty() {
                return Some((
                    left.replace('_', " ").trim().to_string(),
                    right
                        .trim_start_matches(|c| c == '_' || c == '-')
                        .replace('_', " ")
                        .trim()
                        .to_string(),
                ));
            }
            continue;
        }
        index += 1;
    }
    None
}

/// Первый артист из списка «A, B & C» / «A/B» / «A feat. B».
pub fn first_artist(artist: &str) -> String {
    let lower = artist.to_lowercase();
    let mut cut = artist.len();
    for marker in [
        ", ", " & ", "/", " feat. ", " feat ", " ft. ", " ft ", " x ", " vs. ", " with ",
    ] {
        if let Some(index) = lower.find(marker) {
            cut = cut.min(index);
        }
    }
    let head = artist[..cut].trim();
    if head.is_empty() {
        artist.trim().to_string()
    } else {
        head.to_string()
    }
}

/// Варианты запроса в порядке приоритета: чистая пара, первый артист,
/// разбиения «Artists - Title» / «artist_title_...», «сырое» название, транслит.
pub fn build_search_candidates_with_translit(artist: &str, title: &str) -> Vec<(String, String)> {
    let mut result: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut push = |artist: String, title: String, result: &mut Vec<(String, String)>| {
        let artist = artist.trim().to_string();
        let title = title.trim().to_string();
        if !title.is_empty() && seen.insert((artist.clone(), title.clone())) {
            result.push((artist, title));
        }
    };

    let clean_artist = clean_artist_for_search(artist);
    let clean_title = clean_title_for_search(title);
    let raw_title = collapse_spaces(title);
    let first = clean_artist_for_search(&first_artist(artist));

    // 1) Основная пара: очищенные артист и название.
    push(clean_artist.clone(), clean_title.clone(), &mut result);
    // 2) Только первый артист из списка «A, B & C» / «A/B».
    if first != clean_artist && !first.is_empty() {
        push(first.clone(), clean_title.clone(), &mut result);
        if raw_title != clean_title {
            push(first, raw_title.clone(), &mut result);
        }
    }
    // 3) Разбиения по разделителям: «Artists - Title», «artist_-_Title_...».
    for pair in build_search_candidates(artist, title) {
        let polished = polish_pair(&pair.0, &pair.1);
        push(polished.0, polished.1, &mut result);
    }
    // 4) Название, склеенное подчёркиваниями с мусорным хвостом
    //    («low_roar_-_Ill_Keep_Coming_A_Hideo_Kojima_game_...»).
    for pair in underscore_prefix_pairs(title) {
        let polished = polish_pair(&pair.0, &pair.1);
        push(polished.0, polished.1, &mut result);
    }
    // 5) «Сырое» название — иногда подчёркивания помогают поиску.
    if raw_title != clean_title {
        let raw_clean = collapse_spaces(&raw_title.replace('_', " "));
        push(clean_artist.clone(), raw_clean.clone(), &mut result);
        // Список артистов без запятых: «LUVU, SALUKI» → «LUVU SALUKI».
        let plain = plain_artist(&clean_artist);
        if plain != clean_artist {
            push(plain.clone(), raw_clean, &mut result);
        }
        let plain_first = plain_artist(&first_artist(artist));
        if plain_first != plain && !plain_first.is_empty() {
            push(plain_first, raw_title.clone(), &mut result);
        }
    }
    // 6) Транслитерация латиницы в кириллицу.
    if let Some(pair) = transliterated_candidate(artist, title) {
        let polished = polish_pair(&pair.0, &pair.1);
        push(polished.0, polished.1, &mut result);
    }
    result
}

fn transliterated_candidate(artist: &str, title: &str) -> Option<(String, String)> {
    let artist_needs = has_latin(artist) && !has_cyrillic(artist);
    let title_needs = has_latin(title) && !has_cyrillic(title);
    if !artist_needs && !title_needs {
        return None;
    }
    let new_title = if title_needs {
        transliterate_to_cyrillic(title)
    } else {
        title.to_string()
    };
    if new_title.trim().is_empty() {
        return None;
    }
    let new_artist = if artist_needs {
        transliterate_to_cyrillic(artist)
    } else {
        artist.to_string()
    };
    Some((new_artist, new_title))
}

fn build_search_candidates(artist: &str, title: &str) -> Vec<(String, String)> {
    let mut result: Vec<(String, String)> = Vec::new();
    let add = |list: &mut Vec<(String, String)>, a: &str, t: &str| {
        let a = a.trim().to_string();
        let t = t.trim().to_string();
        if !t.is_empty() {
            list.push((a, t));
        }
    };
    add(&mut result, artist, title);
    if let Some((left, right)) = split_artist_title(title) {
        add(&mut result, &left, &right);
        add(&mut result, &right, &left);
    }
    if let Some((left, right)) = split_artist_title(artist) {
        add(&mut result, &left, &right);
    }
    result
}

fn artist_key(value: &str) -> String {
    collapse_spaces(&value.to_lowercase().replace('_', " "))
}

pub fn is_unknown_artist(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(UNKNOWN_ARTIST) {
        return true;
    }
    // Артист-мусор: только цифры, номер трека, «unknown», знаки.
    let meaningful = trimmed
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>();
    if meaningful.is_empty() {
        return true;
    }
    if meaningful.chars().count() <= 2
        && trimmed
            .chars()
            .all(|c| c.is_numeric() || !c.is_alphanumeric())
    {
        return true;
    }
    matches!(
        trimmed.to_lowercase().as_str(),
        "unknown" | "unknown artist" | "неизвестен" | "va" | "various artists"
    )
}

fn match_score(candidate: &str, wanted: &str, weight: i32) -> i32 {
    let a = artist_key(candidate);
    let b = artist_key(wanted);
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    if a == b {
        weight + 2
    } else if a.contains(&b) || b.contains(&a) {
        weight
    } else {
        0
    }
}

fn title_key(value: &str) -> String {
    clean_text(value)
        .to_lowercase()
        .replace('ё', "е")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn edit_distance(a: &[char], b: &[char], limit: usize) -> usize {
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        let mut row_min = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + cost);
            if current[j] < row_min {
                row_min = current[j];
            }
        }
        if row_min > limit {
            return limit + 1;
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

fn title_match_score(candidate: &str, wanted: &str) -> i32 {
    let a = title_key(candidate);
    let b = title_key(wanted);
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    if a == b {
        return TITLE_WEIGHT + 4;
    }
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let shortest = a_chars.len().min(b_chars.len());
    if shortest < 4 {
        return 0;
    }
    let allowed = if a_chars.len().max(b_chars.len()) >= 12 {
        2
    } else {
        1
    };
    if edit_distance(&a_chars, &b_chars, allowed) <= allowed {
        TITLE_WEIGHT + 2
    } else {
        0
    }
}

#[allow(dead_code)]
pub fn titles_match(candidate: &str, wanted: &str) -> bool {
    title_match_score(candidate, wanted) > 0
}
/// Оценка найденного результата: 0 — не подходит, больше — лучше.
pub fn result_score(
    candidate_artist: &str,
    candidate_title: &str,
    wanted_artist: &str,
    wanted_title: &str,
) -> i32 {
    let title_score = title_match_score(candidate_title, wanted_title);
    if title_score == 0 {
        return 0;
    }
    if is_unknown_artist(wanted_artist) {
        return title_score;
    }
    let artist_score = match_score(
        &clean_text(candidate_artist),
        &clean_text(wanted_artist),
        ARTIST_WEIGHT,
    );
    if artist_score == 0 {
        return 0;
    }
    title_score + artist_score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_drops_brackets_and_noise() {
        assert_eq!(
            clean_text("feelslikeimfallinginlove (Single Version)"),
            "feelslikeimfallinginlove"
        );
        assert_eq!(clean_text("Song [Official Video]"), "Song");
        assert_eq!(clean_text("Song - Remastered"), "Song");
        assert_eq!(clean_text("Song - Official Audio"), "Song");
        assert_eq!(clean_text("  Plain   Title  "), "Plain Title");
    }

    #[test]
    fn clean_text_drops_site_noise_and_file_number() {
        assert_eq!(
            clean_text("A$THMA BOYS - ALL EYEZ ON US (hitmo.net)1"),
            "A$THMA BOYS - ALL EYEZ ON US"
        );
        // clean_text не трогает подчёркивания — это делает уровень запроса,
        // но домен с нумерацией убирает и здесь.
        assert_eq!(
            clean_text("Linkin_Park_-_A_Place_for_My_Head_(SkySound7.net)"),
            "Linkin_Park_-_A_Place_for_My_Head_"
        );
    }

    #[test]
    fn split_artist_title_handles_bare_hyphen_and_underscores() {
        assert_eq!(
            split_artist_title("Linkin Park-Given Up"),
            Some(("Linkin Park".to_string(), "Given Up".to_string()))
        );
        // Одиночный дефис внутри слова не разрезаем.
        assert_eq!(split_artist_title("Spider-Man"), None);
        // «low_roar_-_Title» → разделитель это группа «_-_».
        assert_eq!(
            split_artist_title("low_roar_-_Ill_Keep_Coming"),
            Some(("low roar".to_string(), "Ill Keep Coming".to_string()))
        );
    }

    #[test]
    fn first_artist_handles_slash_and_comma() {
        assert_eq!(first_artist("Playboi Carti/Travis Scott"), "Playboi Carti");
        assert_eq!(first_artist("LUVU, SALUKI"), "LUVU");
        assert_eq!(first_artist("A & B"), "A");
    }

    #[test]
    fn underscore_prefixes_cut_junk_tail() {
        let pairs = underscore_prefix_pairs(
            "low_roar_-_Ill_Keep_Coming_A_Hideo_Kojima_game_Death_Stranding_OST_67213963",
        );
        assert!(pairs.contains(&("low roar".to_string(), "Ill Keep Coming".to_string())));
    }

    #[test]
    fn candidates_prefer_first_artist_and_clean_title() {
        let list = build_search_candidates_with_translit("Playboi Carti/Travis Scott", "CRUSH");
        assert!(list.contains(&("Playboi Carti".to_string(), "CRUSH".to_string())));
        let list = build_search_candidates_with_translit("LUVU, SALUKI", "b_b");
        assert!(list.contains(&("LUVU".to_string(), "b_b".to_string())));
    }

    #[test]
    fn clean_title_and_artist_handle_underscores() {
        // Как в мобильной версии: в названии подчёркивания удаляются полностью.
        assert_eq!(clean_title_for_search("low_roar_-_Song"), "lowroar-Song");
        // В исполнителе — заменяются на пробел.
        assert_eq!(clean_artist_for_search("low_roar"), "low roar");
    }

    #[test]
    fn split_artist_title_works() {
        assert_eq!(
            split_artist_title("Linkin Park - A Place for My Head"),
            Some(("Linkin Park".to_string(), "A Place for My Head".to_string()))
        );
        assert_eq!(split_artist_title("NoSeparator"), None);
    }

    #[test]
    fn candidates_include_swapped_and_cleaned() {
        let list = build_search_candidates_with_translit("", "Artist - Title");
        assert!(list.contains(&("Artist".to_string(), "Title".to_string())));
        assert!(list.contains(&("Title".to_string(), "Artist".to_string())));
    }

    #[test]
    fn transliteration_adds_cyrillic_variant() {
        let list = build_search_candidates_with_translit("Saluki", "Sumki");
        assert!(
            list.iter()
                .any(|(artist, _)| artist.contains('а') || artist.contains('С')),
            "должен появиться кириллический вариант: {list:?}"
        );
    }

    #[test]
    fn score_rejects_wrong_artist() {
        assert_eq!(
            result_score("Damons", "Dragula's Best", "Saluki", "TWISTED METAL"),
            0
        );
    }

    #[test]
    fn score_accepts_exact_match() {
        let score = result_score("SALUKI", "SUMKI", "Saluki", "SUMKI");
        assert!(score >= 9, "точное совпадение должно давать много: {score}");
    }

    #[test]
    fn score_tolerates_small_typos() {
        assert!(
            result_score(
                "Coldplay",
                "A Sky Full of Star",
                "Coldplay",
                "A Sky Full of Stars"
            ) > 0
        );
    }

    #[test]
    fn unknown_artist_scores_by_title_only() {
        assert!(result_score("Anyone", "SUMKI", "Неизвестный исполнитель", "SUMKI") > 0);
    }

    #[test]
    fn titles_match_is_case_and_punctuation_insensitive() {
        assert!(titles_match("WE PRAY", "we pray"));
        assert!(titles_match("Low Roar!", "low roar"));
        assert!(!titles_match("Something Else", "Totally Different"));
    }
}
