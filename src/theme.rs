use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub surface_high: Color32,
    pub text: Color32,
    pub gray: Color32,
    pub dim: Color32,
    pub line: Color32,
    pub accent: Color32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            background: Color32::from_rgb(0x00, 0x00, 0x00),
            surface: Color32::from_rgb(0x0A, 0x0A, 0x0A),
            surface_high: Color32::from_rgb(0x14, 0x14, 0x14),
            text: Color32::from_rgb(0xF2, 0xF2, 0xF2),
            gray: Color32::from_rgb(0x8B, 0x8B, 0x8B),
            dim: Color32::from_rgb(0x5C, 0x5C, 0x5C),
            line: Color32::from_rgb(0x27, 0x27, 0x27),
            accent: Color32::from_rgb(0xD7, 0x19, 0x21),
        }
    }
}

impl Palette {
    pub fn colors(&self) -> [u32; 8] {
        [
            self.background.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.background.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.background.to_srgba_unmultiplied()[2] as u32,
            self.surface.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.surface.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.surface.to_srgba_unmultiplied()[2] as u32,
            self.surface_high.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.surface_high.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.surface_high.to_srgba_unmultiplied()[2] as u32,
            self.text.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.text.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.text.to_srgba_unmultiplied()[2] as u32,
            self.gray.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.gray.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.gray.to_srgba_unmultiplied()[2] as u32,
            self.dim.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.dim.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.dim.to_srgba_unmultiplied()[2] as u32,
            self.line.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.line.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.line.to_srgba_unmultiplied()[2] as u32,
            self.accent.to_srgba_unmultiplied()[0] as u32 * 0x10000
                + self.accent.to_srgba_unmultiplied()[1] as u32 * 0x100
                + self.accent.to_srgba_unmultiplied()[2] as u32,
        ]
    }

    pub fn from_colors(c: [u32; 8]) -> Self {
        let f = |v: u32| {
            Color32::from_rgb(
                ((v >> 16) & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                (v & 0xFF) as u8,
            )
        };
        Self {
            background: f(c[0]),
            surface: f(c[1]),
            surface_high: f(c[2]),
            text: f(c[3]),
            gray: f(c[4]),
            dim: f(c[5]),
            line: f(c[6]),
            accent: f(c[7]),
        }
    }

    pub fn slots(&self) -> [(&'static str, Color32); 8] {
        [
            ("ФОН", self.background),
            ("ПОВЕРХНОСТЬ", self.surface),
            ("ПОВЕРХНОСТЬ 2", self.surface_high),
            ("ОСНОВНОЙ ТЕКСТ", self.text),
            ("СЕРЫЙ", self.gray),
            ("ТУСКЛЫЙ", self.dim),
            ("ЛИНИИ", self.line),
            ("АКЦЕНТ", self.accent),
        ]
    }

    pub fn with_slot(&self, index: usize, color: Color32) -> Self {
        let mut next = *self;
        match index {
            0 => next.background = color,
            1 => next.surface = color,
            2 => next.surface_high = color,
            3 => next.text = color,
            4 => next.gray = color,
            5 => next.dim = color,
            6 => next.line = color,
            _ => next.accent = color,
        }
        next
    }

    pub fn lerp_to(&self, other: Color32, t: f32) -> Palette {
        let mix = |a: Color32, b: Color32| -> Color32 {
            Color32::from_rgb(
                (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
                (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
                (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
            )
        };
        Palette {
            background: mix(self.background, other),
            surface: mix(self.surface, other),
            surface_high: mix(self.surface_high, other),
            text: mix(self.text, other),
            gray: mix(self.gray, other),
            dim: mix(self.dim, other),
            line: mix(self.line, other),
            accent: mix(self.accent, other),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub palette: Palette,
    pub adaptive: bool,
}

pub fn builtin_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "glyph".into(),
            name: "PIXTONE".into(),
            palette: Palette::default(),
            adaptive: false,
        },
        Preset {
            id: "amber".into(),
            name: "AMBER".into(),
            palette: Palette {
                background: Color32::from_rgb(0x05, 0x04, 0x03),
                surface: Color32::from_rgb(0x0D, 0x0B, 0x07),
                surface_high: Color32::from_rgb(0x17, 0x13, 0x0C),
                text: Color32::from_rgb(0xF7, 0xF1, 0xE3),
                gray: Color32::from_rgb(0xA3, 0x96, 0x7A),
                dim: Color32::from_rgb(0x6B, 0x60, 0x49),
                line: Color32::from_rgb(0x2B, 0x24, 0x19),
                accent: Color32::from_rgb(0xFF, 0xB0, 0x00),
            },
            adaptive: false,
        },
        Preset {
            id: "acid".into(),
            name: "ACID".into(),
            palette: Palette {
                background: Color32::from_rgb(0x00, 0x00, 0x00),
                surface: Color32::from_rgb(0x07, 0x0A, 0x04),
                surface_high: Color32::from_rgb(0x0F, 0x15, 0x08),
                text: Color32::from_rgb(0xF0, 0xFF, 0xE8),
                gray: Color32::from_rgb(0x93, 0xA3, 0x82),
                dim: Color32::from_rgb(0x58, 0x63, 0x4D),
                line: Color32::from_rgb(0x1E, 0x29, 0x17),
                accent: Color32::from_rgb(0xA6, 0xFF, 0x00),
            },
            adaptive: false,
        },
        Preset {
            id: "ice".into(),
            name: "ICE".into(),
            palette: Palette {
                background: Color32::from_rgb(0x03, 0x06, 0x0B),
                surface: Color32::from_rgb(0x07, 0x0C, 0x14),
                surface_high: Color32::from_rgb(0x0D, 0x15, 0x20),
                text: Color32::from_rgb(0xEA, 0xF3, 0xFF),
                gray: Color32::from_rgb(0x8C, 0xA3, 0xBD),
                dim: Color32::from_rgb(0x56, 0x6B, 0x85),
                line: Color32::from_rgb(0x16, 0x22, 0x2F),
                accent: Color32::from_rgb(0x2F, 0xA8, 0xFF),
            },
            adaptive: false,
        },
        Preset {
            id: "violet".into(),
            name: "VIOLET".into(),
            palette: Palette {
                background: Color32::from_rgb(0x06, 0x03, 0x10),
                surface: Color32::from_rgb(0x0B, 0x07, 0x18),
                surface_high: Color32::from_rgb(0x14, 0x0D, 0x25),
                text: Color32::from_rgb(0xF1, 0xEC, 0xFF),
                gray: Color32::from_rgb(0xA0, 0x92, 0xC4),
                dim: Color32::from_rgb(0x62, 0x55, 0x80),
                line: Color32::from_rgb(0x25, 0x1C, 0x3A),
                accent: Color32::from_rgb(0xB1, 0x4B, 0xFF),
            },
            adaptive: false,
        },
        Preset {
            id: "mono".into(),
            name: "MONO".into(),
            palette: Palette {
                background: Color32::BLACK,
                surface: Color32::from_rgb(0x0A, 0x0A, 0x0A),
                surface_high: Color32::from_rgb(0x16, 0x16, 0x16),
                text: Color32::WHITE,
                gray: Color32::from_rgb(0x9A, 0x9A, 0x9A),
                dim: Color32::from_rgb(0x5E, 0x5E, 0x5E),
                line: Color32::from_rgb(0x2A, 0x2A, 0x2A),
                accent: Color32::WHITE,
            },
            adaptive: false,
        },
        Preset {
            id: "adaptive".into(),
            name: "ADAPTIVE".into(),
            palette: Palette::default(),
            adaptive: true,
        },
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomPreset {
    pub id: String,
    pub name: String,
    pub colors: [u32; 8],
}

impl CustomPreset {
    pub fn palette(&self) -> Palette {
        Palette::from_colors(self.colors)
    }

    pub fn as_preset(&self) -> Preset {
        Preset {
            id: self.id.clone(),
            name: self.name.clone(),
            palette: self.palette(),
            adaptive: false,
        }
    }
}

pub struct Theme {
    pub preset_id: String,
    pub base: Palette,
    pub cover: Option<Palette>,
    pub custom: Vec<CustomPreset>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            preset_id: "glyph".into(),
            base: Palette::default(),
            cover: None,
            custom: Vec::new(),
        }
    }
}

impl Theme {
    pub fn adaptive(&self) -> bool {
        self.preset_id == "adaptive"
    }

    pub fn palette(&self) -> Palette {
        if self.preset_id == "adaptive" {
            self.cover.unwrap_or_default()
        } else {
            self.base
        }
    }

    pub fn all_presets(&self) -> Vec<Preset> {
        let mut list = builtin_presets();
        list.extend(self.custom.iter().map(CustomPreset::as_preset));
        list
    }

    pub fn preset_name(&self) -> String {
        self.all_presets()
            .into_iter()
            .find(|p| p.id == self.preset_id)
            .map(|p| p.name)
            .unwrap_or_else(|| "PIXTONE".into())
    }

    pub fn apply(&mut self, preset: &Preset) {
        self.preset_id = preset.id.clone();
        if !preset.adaptive {
            self.base = preset.palette;
        }
    }

    pub fn is_custom(&self, id: &str) -> bool {
        self.custom.iter().any(|p| p.id == id)
    }

    pub fn save_custom(&mut self, id: Option<String>, name: String, palette: Palette) -> String {
        let id = id.unwrap_or_else(|| format!("custom_{}", now_millis()));
        let entry = CustomPreset {
            id: id.clone(),
            name: if name.trim().is_empty() {
                "PRESET".into()
            } else {
                name.trim().to_string()
            },
            colors: palette.colors(),
        };
        if let Some(existing) = self.custom.iter_mut().find(|p| p.id == id) {
            *existing = entry;
        } else {
            self.custom.push(entry);
        }
        self.preset_id = id.clone();
        self.base = palette;
        id
    }

    pub fn delete_custom(&mut self, id: &str) {
        self.custom.retain(|p| p.id != id);
        if self.preset_id == id {
            self.preset_id = "glyph".into();
            self.base = Palette::default();
        }
    }

    /// Канонический JSON-экспорт: тот же формат, что читает `pixtone-themes.txt`.
    pub fn export_json(&self) -> String {
        let themes: Vec<serde_json::Value> = self
            .custom
            .iter()
            .map(|p| {
                let colors = serde_json::json!({
                    "background": argb_hex(p.colors[0]),
                    "surface": argb_hex(p.colors[1]),
                    "surfaceHigh": argb_hex(p.colors[2]),
                    "text": argb_hex(p.colors[3]),
                    "gray": argb_hex(p.colors[4]),
                    "dim": argb_hex(p.colors[5]),
                    "line": argb_hex(p.colors[6]),
                    "accent": argb_hex(p.colors[7]),
                });
                serde_json::json!({ "name": p.name, "colors": colors })
            })
            .collect();
        serde_json::to_string_pretty(&serde_json::json!({
            "app": "PIXTONE",
            "kind": "theme-presets",
            "version": 1,
            "themes": themes,
        }))
        .unwrap_or_default()
    }

    /// Текстовый экспорт: заголовок, затем блоки `THEME <имя>` и по строке цвета.
    /// Оставлен ради обратной совместимости и тестов; приложение экспортирует JSON.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn export_text(&self) -> String {
        let mut out = String::new();
        out.push_str("# PIXTONE THEMES\n");
        out.push_str("# 1\n");
        out.push_str("# name=<THEME NAME>\n");
        out.push_str("# colors: 8 lines of #AARRGGBB (background, surface, surface_high, line, text, gray, dim, accent)\n\n");
        for preset in &self.custom {
            out.push_str(&format!("THEME {}\n", preset.name));
            for color in preset.colors.iter() {
                out.push_str(&format!("#FF{:06X}\n", color & 0x00FF_FFFF));
            }
            out.push('\n');
        }
        out
    }

    /// Текстовый импорт: читает блоки `THEME <имя>` + 8 строк цветов.
    pub fn import_text(&mut self, text: &str) -> Result<(usize, usize), String> {
        let mut items: Vec<(String, Vec<u32>)> = Vec::new();
        let mut current_name: Option<String> = None;
        let mut current_colors: Vec<u32> = Vec::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(name) = line.strip_prefix("THEME ") {
                if let Some(name) = current_name.take() {
                    items.push((name, std::mem::take(&mut current_colors)));
                }
                current_name = Some(name.trim().chars().take(28).collect());
                current_colors.clear();
                continue;
            }
            if current_name.is_none() {
                continue;
            }
            if line.starts_with('#') && !looks_like_color(line) {
                continue;
            }
            if current_colors.len() < 8 {
                if let Some(color) = parse_argb(line) {
                    current_colors.push(color);
                }
            }
        }
        if let Some(name) = current_name.take() {
            items.push((name, current_colors));
        }
        if items.is_empty() {
            return Err("В файле не найдены темы".to_string());
        }
        let mut added = 0usize;
        let mut skipped = 0usize;
        for (index, (name, colors)) in items.into_iter().enumerate() {
            if colors.len() < 8 {
                continue;
            }
            let mut parsed = [0u32; 8];
            parsed.copy_from_slice(&colors[..8]);
            let name = if name.trim().is_empty() {
                "PRESET".to_string()
            } else {
                name
            };
            if self
                .custom
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&name) && p.colors == parsed)
            {
                skipped += 1;
                continue;
            }
            let mut unique = name.clone();
            let mut suffix = 2;
            while self
                .custom
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&unique))
            {
                unique = format!("{name} {suffix}");
                suffix += 1;
            }
            self.custom.push(CustomPreset {
                id: format!("custom_{}_{}", now_millis(), index),
                name: unique,
                colors: parsed,
            });
            added += 1;
        }
        if added == 0 && skipped == 0 {
            return Err("В файле не найдены темы".to_string());
        }
        Ok((added, skipped))
    }

    pub fn import_json(&mut self, text: &str) -> Result<(usize, usize), String> {
        let text = text.trim_start_matches('\u{feff}');
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|_| "В файле не найдены темы".to_string())?;
        let list = value
            .get("themes")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "В файле не найдены темы".to_string())?;
        let mut added = 0usize;
        let mut skipped = 0usize;
        for (index, item) in list.iter().enumerate() {
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("PRESET")
                .chars()
                .take(NAME_LIMIT)
                .collect::<String>();
            let Some(parsed) = parse_colors(item.get("colors")) else {
                continue;
            };
            if self
                .custom
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&name) && p.colors == parsed)
            {
                skipped += 1;
                continue;
            }
            let mut unique = name.clone();
            let mut suffix = 2;
            while self
                .custom
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&unique))
            {
                unique = format!("{name} {suffix}");
                suffix += 1;
            }
            self.custom.push(CustomPreset {
                id: format!("custom_{}_{}", now_millis(), index),
                name: unique,
                colors: parsed,
            });
            added += 1;
        }
        if added == 0 && skipped == 0 {
            return Err("В файле не найдены темы".into());
        }
        Ok((added, skipped))
    }
}

/// Максимальная длина имени темы (как в редакторе).
const NAME_LIMIT: usize = 28;

/// Цвет как `#AARRGGBB`.
fn argb_hex(rgb: u32) -> String {
    format!("#FF{:06X}", rgb & 0x00FF_FFFF)
}

/// Порядок ключей в объекте `colors` совпадает с индексами палитры.
const COLOR_KEYS: [&str; 8] = [
    "background",
    "surface",
    "surfaceHigh",
    "text",
    "gray",
    "dim",
    "line",
    "accent",
];

/// Читает `colors` темы: объект с именованными ключами (канон) или
/// устаревший массив из 8 строк.
fn parse_colors(value: Option<&serde_json::Value>) -> Option<[u32; 8]> {
    let value = value?;
    let mut parsed = [0u32; 8];
    if let Some(object) = value.as_object() {
        for (slot, key) in COLOR_KEYS.iter().enumerate() {
            let color = object
                .get(*key)
                .and_then(|v| v.as_str())
                .and_then(parse_argb)?;
            parsed[slot] = color;
        }
        return Some(parsed);
    }
    let array = value.as_array()?;
    if array.len() < 8 {
        return None;
    }
    for (slot, item) in parsed.iter_mut().enumerate() {
        *item = array[slot].as_str().and_then(parse_argb)?;
    }
    Some(parsed)
}

fn parse_argb(raw: &str) -> Option<u32> {
    let hex = raw.trim().trim_start_matches('#');
    let value = u32::from_str_radix(hex, 16).ok()?;
    let rgb = if hex.len() == 8 {
        value & 0x00FF_FFFF
    } else {
        value
    };
    Some(rgb)
}

/// Похоже ли на цвет `#RRGGBB` / `#AARRGGBB` (в отличие от комментария).
fn looks_like_color(raw: &str) -> bool {
    let hex = raw.trim().trim_start_matches('#');
    (hex.len() == 6 || hex.len() == 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn adaptive_palette(path: &str) -> Option<Palette> {
    let img = image::open(path).ok()?.thumbnail(32, 32).to_rgb8();
    let mut sum = [0f64; 3];
    let mut weight = 0f64;
    for pixel in img.pixels() {
        let (r, g, b) = (
            pixel[0] as f32 / 255.0,
            pixel[1] as f32 / 255.0,
            pixel[2] as f32 / 255.0,
        );
        let (h, s, v) = rgb_to_hsv(r, g, b);
        if s < 0.12 || v < 0.10 {
            continue;
        }
        let (rr, gg, bb) = hsv_to_rgb(h, s.min(0.9), v);
        let w = (s * v) as f64;
        sum[0] += rr as f64 * w;
        sum[1] += gg as f64 * w;
        sum[2] += bb as f64 * w;
        weight += w;
    }
    if weight < 0.5 {
        return None;
    }
    let avg = [
        (sum[0] / weight) as f32,
        (sum[1] / weight) as f32,
        (sum[2] / weight) as f32,
    ];
    let (h, s, _) = rgb_to_hsv(avg[0], avg[1], avg[2]);
    let tint = |v: f32, sat: f32| {
        let (r, g, b) = hsv_to_rgb(h, sat, v);
        Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
    };
    let (tr, tg, tb) = hsv_to_rgb(h, (s * 0.25).min(0.35), 0.96);
    Some(Palette {
        background: tint(0.055, (s * 0.45).min(0.5)),
        surface: tint(0.10, (s * 0.4).min(0.45)),
        surface_high: tint(0.16, (s * 0.35).min(0.4)),
        text: Color32::from_rgb((tr * 255.0) as u8, (tg * 255.0) as u8, (tb * 255.0) as u8),
        gray: tint(0.62, (s * 0.35).min(0.45)),
        dim: tint(0.40, (s * 0.40).min(0.45)),
        line: tint(0.19, (s * 0.45).min(0.5)),
        accent: tint(0.92, s.max(0.55)),
    })
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    (h, if max == 0.0 { 0.0 } else { delta / max }, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h * 6.0).floor() as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r + m, g + m, b + m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme_with_one() -> Theme {
        let mut theme = Theme::default();
        theme.custom.push(CustomPreset {
            id: "custom_1".into(),
            name: "MY THEME".into(),
            colors: [
                0x0A0A0A, 0x141414, 0x1E1E1E, 0x2A2A2A, 0xFFFFFF, 0x9A9A9A, 0x5A5A5A, 0xFF3B30,
            ],
        });
        theme
    }

    #[test]
    fn text_export_contains_header_and_colors() {
        let text = theme_with_one().export_text();
        assert!(text.starts_with("# PIXTONE THEMES"));
        assert!(text.contains("THEME MY THEME"));
        assert!(text.contains("#FF0A0A0A"));
        assert!(text.contains("#FFFF3B30"));
    }

    #[test]
    fn text_roundtrip_restores_theme() {
        let source = theme_with_one();
        let text = source.export_text();
        let mut target = Theme::default();
        let (added, skipped) = target.import_text(&text).expect("импорт должен пройти");
        assert_eq!(added, 1);
        assert_eq!(skipped, 0);
        assert_eq!(target.custom.len(), 1);
        assert_eq!(target.custom[0].name, "MY THEME");
        assert_eq!(target.custom[0].colors, source.custom[0].colors);
    }

    #[test]
    fn text_import_skips_duplicates() {
        let text = theme_with_one().export_text();
        let mut theme = theme_with_one();
        let (added, skipped) = theme.import_text(&text).expect("импорт должен пройти");
        assert_eq!(added, 0);
        assert_eq!(skipped, 1);
        assert_eq!(theme.custom.len(), 1);
    }

    #[test]
    fn text_import_rejects_garbage() {
        let mut theme = Theme::default();
        assert!(theme.import_text("просто текст без тем").is_err());
    }

    #[test]
    fn text_import_accepts_multiple_themes() {
        let mut text = theme_with_one().export_text();
        text.push_str("THEME SECOND\n");
        for color in [
            "#FF000000",
            "#FF111111",
            "#FF222222",
            "#FF333333",
            "#FFFFFFFF",
            "#FFAAAAAA",
            "#FF555555",
            "#FF00FF00",
        ] {
            text.push_str(color);
            text.push('\n');
        }
        let mut theme = Theme::default();
        let (added, _) = theme.import_text(&text).expect("импорт должен пройти");
        assert_eq!(added, 2);
        assert_eq!(theme.custom.len(), 2);
    }

    /// Реальный формат `pixtone-themes.txt`: `colors` — объект с ключами.
    const PIXTONE_THEMES: &str = r##"{
  "app": "PIXTONE",
  "kind": "theme-presets",
  "version": 1,
  "themes": [
    {
      "name": "MY PRESET 1",
      "colors": {
        "background": "#FF000000",
        "surface": "#FF0A0A0A",
        "surfaceHigh": "#FF141414",
        "text": "#FFF255F2",
        "gray": "#FF8B8B8B",
        "dim": "#FF5C5C5C",
        "line": "#FF272727",
        "accent": "#FFD71921"
      }
    },
    {
      "name": "Halloween",
      "colors": {
        "background": "#FF050517",
        "surface": "#FF0D0D21",
        "surfaceHigh": "#FF16162E",
        "text": "#FFEFC88B",
        "gray": "#FF6B6B8F",
        "dim": "#FFA38D6B",
        "line": "#FF262642",
        "accent": "#FFCF5C36"
      }
    },
    {
      "name": "MY PRESET 3",
      "colors": {
        "background": "#FF380517",
        "surface": "#FF0D0D21",
        "surfaceHigh": "#FF16162E",
        "text": "#FF39C88B",
        "gray": "#FF6B6B8F",
        "dim": "#FFA38D6B",
        "line": "#FF262642",
        "accent": "#FFCF5C36"
      }
    }
  ]
}"##;

    #[test]
    fn imports_named_color_object() {
        let mut theme = Theme::default();
        let (added, skipped) = theme
            .import_json(PIXTONE_THEMES)
            .expect("импорт должен пройти");
        assert_eq!(added, 3);
        assert_eq!(skipped, 0);
        assert_eq!(theme.custom.len(), 3);
        assert_eq!(theme.custom[0].name, "MY PRESET 1");
        assert_eq!(
            theme.custom[0].colors,
            [0x000000, 0x0A0A0A, 0x141414, 0xF255F2, 0x8B8B8B, 0x5C5C5C, 0x272727, 0xD71921,]
        );
        assert_eq!(theme.custom[1].name, "Halloween");
    }

    #[test]
    fn json_roundtrip_is_named_object() {
        let source = theme_with_one();
        let json = source.export_json();
        assert!(json.contains("\"surfaceHigh\""));
        assert!(json.contains("\"accent\": \"#FFFF3B30\""));
        let mut target = Theme::default();
        let (added, _) = target.import_json(&json).expect("импорт должен пройти");
        assert_eq!(added, 1);
        assert_eq!(target.custom[0].colors, source.custom[0].colors);
    }

    #[test]
    fn imports_legacy_color_array() {
        let legacy = r##"{
            "app": "PIXTONE", "kind": "theme-presets", "version": 1,
            "themes": [{ "name": "OLD", "colors": [
                "#FF111111", "#FF222222", "#FF333333", "#FF444444",
                "#FF555555", "#FF666666", "#FF777777", "#FF888888"
            ] }]
        }"##;
        let mut theme = Theme::default();
        let (added, _) = theme.import_json(legacy).expect("импорт должен пройти");
        assert_eq!(added, 1);
        assert_eq!(theme.custom[0].colors[7], 0x888888);
    }

    #[test]
    fn imports_json_with_bom() {
        let json = format!("\u{feff}{}", theme_with_one().export_json());
        let mut theme = Theme::default();
        assert!(theme.import_json(&json).is_ok());
    }
}
