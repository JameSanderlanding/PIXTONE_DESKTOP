use crate::audio::Player;
use crate::data::*;
use crate::i18n::{tr, Lang};
use crate::online::OnlineTrack;
use crate::theme::{adaptive_palette, now_millis, Palette, Theme};
use eframe::egui::{self, FontFamily, FontId, Pos2, TextStyle, TextureHandle, Vec2};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Library,
    Albums,
    Favorites,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnlineStatus {
    Idle,
    Loading,
    Ready,
    Empty,
    Failed,
}

pub struct DownloadMsg {
    pub track_id: i64,
    pub path: PathBuf,
    pub error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    Off,
    All,
    One,
}

impl Repeat {
    fn next(self) -> Self {
        match self {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Repeat::Off => "off",
            Repeat::All => "all",
            Repeat::One => "one",
        }
    }

    fn from_code(code: &str) -> Self {
        match code {
            "all" => Repeat::All,
            "one" => Repeat::One,
            _ => Repeat::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    Main,
    Theme,
    Fonts,
    Language,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FontPurpose {
    Body,
    Display,
    Brand,
}

pub struct Queue {
    pub ids: Vec<i64>,
    original: Vec<i64>,
    pub index: usize,
    pub shuffle: bool,
    pub repeat: Repeat,
}

impl Queue {
    fn new(shuffle: bool, repeat: Repeat) -> Self {
        Self {
            ids: Vec::new(),
            original: Vec::new(),
            index: 0,
            shuffle,
            repeat,
        }
    }

    pub fn current(&self) -> Option<i64> {
        self.ids.get(self.index).copied()
    }

    fn set(&mut self, mut ids: Vec<i64>, start: usize) {
        self.original = ids.clone();
        if ids.is_empty() {
            self.ids.clear();
            self.index = 0;
            return;
        }
        let start = start.min(ids.len() - 1);
        if self.shuffle {
            let current = ids.remove(start);
            shuffle_ids(&mut ids);
            ids.insert(0, current);
            self.ids = ids;
            self.index = 0;
        } else {
            self.ids = ids;
            self.index = start;
        }
    }

    fn advance(&mut self, wrap: bool) -> bool {
        if self.ids.is_empty() {
            return false;
        }
        if self.index + 1 < self.ids.len() {
            self.index += 1;
            true
        } else if wrap {
            self.index = 0;
            true
        } else {
            false
        }
    }

    fn back(&mut self, wrap: bool) -> bool {
        if self.ids.is_empty() {
            return false;
        }
        if self.index > 0 {
            self.index -= 1;
            true
        } else if wrap {
            self.index = self.ids.len() - 1;
            true
        } else {
            false
        }
    }

    fn set_shuffle(&mut self, value: bool) {
        if self.shuffle == value {
            return;
        }
        let current = self.current();
        self.shuffle = value;
        if value {
            let mut rest: Vec<i64> = self
                .ids
                .iter()
                .copied()
                .filter(|id| Some(*id) != current)
                .collect();
            shuffle_ids(&mut rest);
            let mut ids = Vec::with_capacity(rest.len() + 1);
            if let Some(id) = current {
                ids.push(id);
            }
            ids.extend(rest);
            self.ids = ids;
            self.index = 0;
        } else {
            self.ids = self.original.clone();
            if let Some(id) = current {
                if let Some(pos) = self.ids.iter().position(|t| *t == id) {
                    self.index = pos;
                }
            }
        }
    }

    fn remove(&mut self, id: i64) {
        self.original.retain(|t| *t != id);
        if let Some(pos) = self.ids.iter().position(|t| *t == id) {
            self.ids.remove(pos);
            if pos < self.index {
                self.index = self.index.saturating_sub(1);
            }
            if self.index >= self.ids.len() {
                self.index = self.ids.len().saturating_sub(1);
            }
        }
    }
}

fn shuffle_ids(items: &mut [i64]) {
    let mut state = now_millis() as u64 ^ 0x9E37_79B9_7F4A_7C15;
    for i in (1..items.len()).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = ((state >> 33) as usize) % (i + 1);
        items.swap(i, j);
    }
}

pub struct Toast {
    pub text: String,
    pub until: Instant,
}

#[derive(Clone)]
pub struct MenuState {
    pub track_id: i64,
    pub pos: Pos2,
}

pub struct TrackEditState {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub tag_title: String,
    pub tag_artist: String,
}

pub struct PlaylistEditor {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub cover: Option<String>,
}

pub struct AddPicker {
    pub track_id: Option<i64>,
    pub playlist_id: Option<i64>,
    pub search: String,
}

/// Состояние пакетного обновления обложек.
pub struct CoverBatch {
    pub ids: Vec<i64>,
    pub index: usize,
    pub failed: usize,
    pub label: String,
}

pub struct ThemeEditor {
    pub id: Option<String>,
    pub name: String,
    pub palette: Palette,
    /// Открытая палитра цвета: индекс слота палитры.
    pub editing: Option<usize>,
}

pub enum ConfirmKind {
    DeleteTracks(Vec<i64>),
    RemoveFavorites(Vec<i64>),
    RemoveFromPlaylist(i64, Vec<i64>),
    DeletePlaylist(i64),
    DeleteAlbums(Vec<String>),
    DeleteTheme(String),
}

pub struct Confirm {
    pub title: String,
    pub message: String,
    pub label: String,
    pub kind: ConfirmKind,
}

#[derive(Clone)]
pub enum Action {
    Play(i64),
    PlayIds(Vec<i64>, usize),
    ToggleFavorite(i64),
    ToggleSelect(i64),
    SelectAll(Vec<i64>),
    ClearSelection,
    ToggleAlbumSelect(String),
    SelectAllAlbums(Vec<String>),
    ClearAlbumSelection,
    DeleteAlbums(Vec<String>),
    OpenMenu(i64, Pos2),
    OpenAlbum(String),
    OpenPlaylist(i64),
    SetTab(Tab),
    OpenSettings,
    OpenPlayer,
    ClosePlayer,
    Back,
    Scan,
    ChooseFolder,
    ChooseTrack,
    UpdateMissingCovers,
    UpdateAllCovers,
    ResetCovers,
    NewPlaylist,
    EditPlaylist(i64),
    DeletePlaylist(i64),
    RemoveFromPlaylist(i64, i64),
    AddToPlaylist(i64),
    EditTrack(i64),
    ShareTrack(i64),
    ChangeCover(i64),
    RefreshCover(i64),
    ResetCover(i64),
    DeleteTrack(i64),
    AddToQueue(i64),
    ApplyPreset(String),
    PlayAll(Vec<i64>),
    DeleteAlbum(String),
    ExportThemes,
    ImportThemes,
    SaveSound,
    ToggleSound,
    ToggleLyrics,
    OpenLyrics(i64),
    DeleteTracks(Vec<i64>),
    RemoveFavorites(Vec<i64>),
    RemoveFromPlaylistMany(i64, Vec<i64>),
    AddTracksToPlaylist(i64),
    ClearPickerSearch,
    CloseLyrics,
    OpenSettingsPage(SettingsPage),
    ToggleFullscreen,
    SetTrackCover(i64, String),
    ClearTrackCover(i64),
    SetPlaylistCover(String),
    RefreshLyrics(i64),
    SaveLyricsSelection(Vec<i64>),
    SeekFraction(f32),
    SeekTo(i64),
    ClearQueue,
    DeleteTheme(String),
    AddTrackToPlaylist(i64, i64),
    AddPlaylistTrack(i64, i64),
    OnlineSearch,
    OnlinePlay(String),
    OnlineFavorite(String),
    OnlineQueue(String),
    OnlineAddToPlaylist(String),
    OnlineRemoveHistory(i64),
}

pub struct PixtonApp {
    pub(crate) prefs: Prefs,
    pub(crate) data_dir: PathBuf,
    pub(crate) art_dir: PathBuf,
    pub(crate) db: Option<Db>,
    pub(crate) tracks: Vec<Track>,
    pub(crate) playlists: Vec<Playlist>,
    pub(crate) playlist_tracks: Vec<i64>,
    pub(crate) theme: Theme,
    pub(crate) lang: Lang,
    pub(crate) tab: Tab,
    pub(crate) open_playlist: Option<i64>,
    pub(crate) open_album: Option<String>,
    pub(crate) show_player: bool,
    /// Панель текста на экране плеера: false — виден текст, true — управление
    /// (переключение кнопкой «T»).
    pub(crate) player_text_panel: bool,
    pub(crate) show_settings: bool,
    pub(crate) show_sound: bool,
    pub(crate) show_files: bool,
    pub(crate) show_covers: bool,
    /// Нужно перерегистрировать шрифты в egui (после установки/удаления).
    pub(crate) fonts_dirty: bool,
    pub(crate) cover_batch: Option<CoverBatch>,
    pub(crate) show_lyrics: bool,
    pub(crate) lyrics: Option<Lyrics>,
    pub(crate) lyrics_track: Option<i64>,
    pub(crate) lyrics_loading: bool,
    pub(crate) lyrics_error: Option<String>,
    pub(crate) lyrics_rx: Option<Receiver<(i64, Result<Lyrics, String>)>>,
    pub(crate) lyric_quotes: Vec<LyricQuote>,
    /// Открытое окно «картинка цитаты»: индекс цитаты.
    pub(crate) quote_image: Option<usize>,
    /// Готовая картинка и её изменения (перерисовывается при смене настроек).
    pub(crate) quote_preview: Option<egui::TextureHandle>,
    pub(crate) quote_preview_key: String,
    /// Сообщение в окне цитаты (например, об ошибке сохранения).
    pub(crate) quote_notice: Option<String>,
    pub(crate) lyrics_selected: BTreeSet<usize>,
    pub(crate) lyrics_show_quotes: bool,
    pub(crate) lyrics_notice: Option<(Instant, String)>,
    /// Автопрокрутка к текущей строке: выключается, когда пользователь
    /// прокручивает текст сам, и возвращается через 10 с бездействия
    /// или когда активная строка доходит до места, где он остановился.
    pub(crate) lyrics_follow: bool,
    /// Когда пользователь последний раз прокручивал текст вручную.
    pub(crate) lyrics_manual_at: Option<Instant>,
    /// Позиция прокрутки, на которой пользователь остановился.
    pub(crate) lyrics_manual_offset: f32,
    /// Индекс активной строки в прошлом кадре (для «строка дошла до пользователя»).
    pub(crate) lyrics_prev_active: Option<usize>,
    /// То же для панели текста на экране плеера — отдельное состояние,
    /// чтобы окно текста и плеер не сбивали друг друга.
    pub(crate) player_lyrics_follow: bool,
    pub(crate) player_lyrics_manual_at: Option<Instant>,
    pub(crate) player_lyrics_manual_offset: f32,
    pub(crate) player_lyrics_prev_active: Option<usize>,
    pub(crate) search: String,
    pub(crate) fav_search: String,
    pub(crate) album_search: String,
    pub(crate) sort_library: TrackSorting,
    pub(crate) sort_favorites: TrackSorting,
    pub(crate) sort_playlist: TrackSorting,
    pub(crate) player: Player,
    pub(crate) queue: Queue,
    pub(crate) now_playing: Option<i64>,
    pub(crate) drag_position: Option<f32>,
    pub(crate) selected: BTreeSet<i64>,
    pub(crate) selection_mode: bool,
    pub(crate) selected_albums: BTreeSet<String>,
    pub(crate) album_selection: bool,
    pub(crate) scan_rx: Option<Receiver<ScanMsg>>,
    pub(crate) scan_found: usize,
    pub(crate) textures: HashMap<String, TextureHandle>,
    pub(crate) attempted_covers: HashMap<String, Instant>,
    pub(crate) mini_center_width: f32,
    /// Ширина ряда кнопок на экране плеера — измеряется один раз,
    /// чтобы точно центрировать его по полосе прогресса.
    /// Отдельные значения для режима текста и режима управления:
    /// у них разные размеры кнопок, значит и разная ширина ряда.
    pub(crate) player_row_width: f32,
    pub(crate) player_controls_row_width: f32,
    /// Различает одиночное/двойное/тройное нажатие кнопки на наушниках.
    pub(crate) media_taps: crate::media_keys::TapTracker,
    pub(crate) marquee_key: String,
    pub(crate) marquee_t0: f64,
    pub(crate) adaptive_cache: HashMap<String, Option<Palette>>,
    pub(crate) toasts: Vec<Toast>,
    pub(crate) toast_counter: u64,
    pub(crate) menu: Option<MenuState>,
    pub(crate) edit_track: Option<TrackEditState>,
    pub(crate) playlist_editor: Option<PlaylistEditor>,
    pub(crate) add_picker: Option<AddPicker>,
    pub(crate) confirm: Option<Confirm>,
    pub(crate) theme_editor: Option<ThemeEditor>,
    pub(crate) settings_page: SettingsPage,
    pub(crate) fullscreen: bool,
    pub(crate) online_query: String,
    pub(crate) online_results: Vec<OnlineTrack>,
    pub(crate) online_status: OnlineStatus,
    pub(crate) online_message: String,
    pub(crate) online_history_ids: Vec<i64>,
    pub(crate) online_rx: Option<Receiver<Result<Vec<OnlineTrack>, String>>>,
    pub(crate) online_debounce: Option<Instant>,
    pub(crate) online_pending: Option<i64>,
    pub(crate) download_rx: Option<Receiver<DownloadMsg>>,
    pub(crate) cover_rx: Option<Receiver<(String, Result<Vec<u8>, String>)>>,
    pub(crate) cover_refresh_rx: Option<Receiver<(i64, Result<Vec<u8>, String>)>>,
    pub(crate) cover_manual_rx: Option<Receiver<(i64, Result<Vec<u8>, String>)>>,
    booted: bool,
    was_playing: bool,
}

impl PixtonApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Глобальные мультимедийные клавиши: кнопка на наушниках.
        // Если их занял другой плеер — просто работаем без них.
        crate::media_keys::start();
        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Pixton");
        let art_dir = data_dir.join("art");
        let _ = std::fs::create_dir_all(&art_dir);
        let prefs = Prefs::load(&data_dir);
        let lang = Lang::from_code(&prefs.language);
        let mut theme = Theme::default();
        theme.preset_id = prefs.preset.clone();
        theme.base = Palette::from_colors(prefs.palette);
        theme.custom = prefs.custom_presets.clone();
        let db = Db::open(&data_dir.join("glyph.db")).ok();
        let tracks = db.as_ref().map(Db::load_tracks).unwrap_or_default();
        let playlists = db.as_ref().map(Db::playlists).unwrap_or_default();
        let repeat = Repeat::from_code(&prefs.repeat);
        let shuffle = prefs.shuffle;
        let volume = prefs.volume.clamp(0.0, 1.0);
        let mut player = Player::new(volume, prefs.fx_speed);
        player.eq_preset = crate::dsp::EqPreset::from_code(&prefs.fx_eq_preset);
        player.eq_bands = prefs.fx_eq_bands.clone();
        player.eq_bands.resize(crate::dsp::BAND_CENTERS.len(), 0);
        player.bass_enabled = prefs.fx_bass_enabled;
        player.bass_strength = prefs.fx_bass_strength;
        player.reverb_enabled = prefs.fx_reverb_enabled;
        player.reverb_room = prefs.fx_reverb_room;
        player.reverb_damp = prefs.fx_reverb_damp;
        player.reverb_wet = prefs.fx_reverb_wet;
        let mut app = Self {
            sort_library: TrackSorting::decode(
                prefs.sort_library.as_deref(),
                TrackSorting::default(),
            ),
            sort_favorites: TrackSorting::decode(
                prefs.sort_favorites.as_deref(),
                TrackSorting {
                    by: TrackSort::Title,
                    reverse: false,
                },
            ),
            sort_playlist: TrackSorting::decode(
                prefs.sort_playlist.as_deref(),
                TrackSorting {
                    by: TrackSort::Playlist,
                    reverse: false,
                },
            ),
            fullscreen: prefs.fullscreen,
            prefs,
            data_dir,
            art_dir,
            db,
            tracks,
            playlists,
            playlist_tracks: Vec::new(),
            theme,
            lang,
            tab: Tab::Library,
            open_playlist: None,
            open_album: None,
            show_player: false,
            player_text_panel: true,
            show_settings: false,
            show_sound: false,
            show_files: false,
            show_covers: false,
            fonts_dirty: false,
            cover_batch: None,
            show_lyrics: false,
            lyrics: None,
            lyrics_track: None,
            lyrics_loading: false,
            lyrics_error: None,
            lyrics_rx: None,
            lyric_quotes: Vec::new(),
            quote_image: None,
            quote_preview: None,
            quote_preview_key: String::new(),
            quote_notice: None,
            lyrics_selected: BTreeSet::new(),
            lyrics_show_quotes: false,
            lyrics_notice: None,
            lyrics_follow: true,
            lyrics_manual_at: None,
            lyrics_manual_offset: 0.0,
            lyrics_prev_active: None,
            player_lyrics_follow: true,
            player_lyrics_manual_at: None,
            player_lyrics_manual_offset: 0.0,
            player_lyrics_prev_active: None,
            search: String::new(),
            fav_search: String::new(),
            album_search: String::new(),
            player,
            queue: Queue::new(shuffle, repeat),
            now_playing: None,
            drag_position: None,
            selected: BTreeSet::new(),
            selection_mode: false,
            selected_albums: BTreeSet::new(),
            album_selection: false,
            scan_rx: None,
            scan_found: 0,
            textures: HashMap::new(),
            attempted_covers: HashMap::new(),
            mini_center_width: 0.0,
            player_row_width: 0.0,
            player_controls_row_width: 0.0,
            media_taps: crate::media_keys::TapTracker::default(),
            marquee_key: String::new(),
            marquee_t0: 0.0,
            adaptive_cache: HashMap::new(),
            toasts: Vec::new(),
            toast_counter: 0,
            menu: None,
            edit_track: None,
            playlist_editor: None,
            add_picker: None,
            confirm: None,
            theme_editor: None,
            settings_page: SettingsPage::Main,
            online_query: String::new(),
            online_results: Vec::new(),
            online_status: OnlineStatus::Idle,
            online_message: String::new(),
            online_history_ids: Vec::new(),
            online_rx: None,
            online_debounce: None,
            online_pending: None,
            download_rx: None,
            cover_rx: None,
            cover_refresh_rx: None,
            cover_manual_rx: None,
            booted: false,
            was_playing: false,
        };
        if app.db.is_none() {
            app.notify("ОШИБКА: НЕ УДАЛОСЬ ОТКРЫТЬ БАЗУ ДАННЫХ");
        }
        if app.theme.adaptive() {
            if let Some(track) = app.current_track() {
                let artwork = track.artwork.clone();
                app.refresh_adaptive(artwork.as_deref());
            }
        }
        app
    }

    pub fn pal(&self) -> Palette {
        self.theme.palette()
    }

    pub fn fam(&self, purpose: FontPurpose) -> FontFamily {
        let id = match purpose {
            FontPurpose::Body => &self.prefs.font_body,
            FontPurpose::Display => &self.prefs.font_display,
            FontPurpose::Brand => &self.prefs.font_brand,
        };
        // Всё, кроме «системного», — именованное семейство шрифта:
        // так работают и встроенные (doto/pixel/grotesk), и загруженные пользователем.
        if id == "system" {
            FontFamily::Proportional
        } else {
            FontFamily::Name(id.as_str().into())
        }
    }

    /// Имя именованного шрифта для роли (None — системный).
    #[allow(dead_code)]
    pub(crate) fn named_font(&self, purpose: FontPurpose) -> Option<String> {
        let id = match purpose {
            FontPurpose::Body => &self.prefs.font_body,
            FontPurpose::Display => &self.prefs.font_display,
            FontPurpose::Brand => &self.prefs.font_brand,
        };
        if id == "system" {
            None
        } else {
            Some(id.clone())
        }
    }
    fn apply_style(&self, ctx: &egui::Context) {
        let p = self.pal();
        let mut style = (*ctx.style()).clone();
        let mut visuals = egui::Visuals::dark();
        visuals.override_text_color = Some(p.text);
        visuals.panel_fill = p.background;
        visuals.window_fill = p.surface;
        visuals.extreme_bg_color = p.background;
        visuals.faint_bg_color = p.surface;
        visuals.code_bg_color = p.surface_high;
        visuals.window_stroke = egui::Stroke::new(1.0_f32, p.line);
        visuals.window_rounding = 0.0.into();
        visuals.menu_rounding = 0.0.into();
        visuals.selection.bg_fill = p.accent;
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, p.background);
        visuals.widgets.noninteractive.bg_fill = p.surface;
        visuals.widgets.noninteractive.weak_bg_fill = p.surface;
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.line);
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        visuals.widgets.inactive.bg_fill = p.surface;
        visuals.widgets.inactive.weak_bg_fill = p.surface;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.line);
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        visuals.widgets.hovered.bg_fill = p.surface_high;
        visuals.widgets.hovered.weak_bg_fill = p.surface_high;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.dim);
        visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, p.accent);
        visuals.widgets.active.bg_fill = p.accent;
        visuals.widgets.active.weak_bg_fill = p.accent;
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, p.accent);
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, p.background);
        visuals.widgets.open.bg_fill = p.surface_high;
        visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, p.line);
        for widget in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.rounding = 1.0.into();
        }
        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.spacing.scroll.bar_width = 6.0;
        style.animation_time = 0.06;
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(24.0, self.fam(FontPurpose::Display)),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(14.0, self.fam(FontPurpose::Body)),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.0, self.fam(FontPurpose::Body)),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.0, self.fam(FontPurpose::Body)),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, self.fam(FontPurpose::Body)),
        );
        ctx.set_style(style);
    }

    pub fn notify(&mut self, text: impl Into<String>) {
        let raw = text.into();
        if raw.is_empty() {
            return;
        }
        // Уведомления создаются с русским ключом — переводим по текущему языку.
        let text = tr(self.lang, &raw).to_string();
        self.toast_counter += 1;
        self.toasts.push(Toast {
            text,
            until: Instant::now() + Duration::from_secs(3),
        });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    pub fn save_prefs(&self) {
        self.prefs.save(&self.data_dir);
    }

    pub fn track_by_id(&self, id: i64) -> Option<&Track> {
        self.tracks.iter().find(|t| t.id == id)
    }

    pub fn current_track(&self) -> Option<&Track> {
        self.now_playing.and_then(|id| self.track_by_id(id))
    }

    pub fn reload_tracks(&mut self) {
        if let Some(db) = &self.db {
            self.tracks = db.load_tracks();
            self.online_history_ids = db.online_history_ids(100);
        }
    }

    pub fn refresh_online_history(&mut self) {
        if let Some(db) = &self.db {
            self.online_history_ids = db.online_history_ids(100);
        }
    }

    pub fn online_history_tracks(&self) -> Vec<Track> {
        self.online_history_ids
            .iter()
            .filter_map(|id| self.track_by_id(*id).cloned())
            .collect()
    }

    /// Список установленных пользовательских шрифтов (имя = имя файла без расширения).
    pub fn user_fonts(&self) -> Vec<String> {
        let dir = crate::user_fonts_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
                    .unwrap_or(false)
            })
            .filter_map(|path| path.file_stem().map(|s| s.to_string_lossy().to_string()))
            .collect();
        names.sort();
        names
    }

    /// Копирует выбранный файл шрифта в каталог шрифтов приложения.
    pub fn add_user_font(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title(tr(self.lang, "Выберите шрифт").to_string())
            .add_filter("Шрифты", &["ttf", "otf", "ttc"])
            .pick_file()
        else {
            return;
        };
        let dir = crate::user_fonts_dir();
        if std::fs::create_dir_all(&dir).is_err() {
            self.notify("НЕ УДАЛОСЬ УСТАНОВИТЬ ШРИФТ");
            return;
        }
        let Some(file_name) = path.file_name() else {
            return;
        };
        let target = dir.join(file_name);
        if std::fs::copy(&path, &target).is_err() {
            self.notify("НЕ УДАЛОСЬ УСТАНОВИТЬ ШРИФТ");
            return;
        }
        self.notify("ШРИФТ УСТАНОВЛЕН");
        self.fonts_dirty = true;
    }

    /// Удаляет пользовательский шрифт по имени и откатывает роли на системный.
    pub fn remove_user_font(&mut self, name: &str) {
        let dir = crate::user_fonts_dir();
        for ext in ["ttf", "otf", "ttc"] {
            let path = dir.join(format!("{name}.{ext}"));
            if path.exists() {
                let _ = std::fs::remove_file(&path);
            }
        }
        let mut changed = false;
        for slot in [
            &mut self.prefs.font_body,
            &mut self.prefs.font_display,
            &mut self.prefs.font_brand,
        ] {
            if slot == name {
                *slot = "system".to_string();
                changed = true;
            }
        }
        if changed {
            self.save_prefs();
        }
        self.notify("ШРИФТ УДАЛЁН");
        self.fonts_dirty = true;
    }

    /// Сбрасывает роли шрифтов к значениям по умолчанию:
    /// body — grotesk, display — doto, brand — doto.
    pub fn reset_fonts(&mut self) {
        if self.prefs.font_body == crate::data::DEFAULT_FONT_BODY
            && self.prefs.font_display == crate::data::DEFAULT_FONT_DISPLAY
            && self.prefs.font_brand == crate::data::DEFAULT_FONT_BRAND
        {
            self.notify("ШРИФТЫ УЖЕ ПО УМОЛЧАНИЮ");
            return;
        }
        self.prefs.font_body = crate::data::DEFAULT_FONT_BODY.to_string();
        self.prefs.font_display = crate::data::DEFAULT_FONT_DISPLAY.to_string();
        self.prefs.font_brand = crate::data::DEFAULT_FONT_BRAND.to_string();
        self.save_prefs();
        self.fonts_dirty = true;
        self.notify("ШРИФТЫ СБРОШЕНЫ");
    }

    pub fn saved_online(&self, online_id: &str) -> Option<&Track> {
        self.tracks
            .iter()
            .find(|t| t.source_id.as_deref() == Some(online_id))
    }

    pub fn start_online_search(&mut self) {
        let query = self.online_query.trim().to_string();
        if query.chars().count() < 2 {
            self.online_rx = None;
            self.online_results.clear();
            self.online_status = OnlineStatus::Idle;
            self.online_message.clear();
            return;
        }
        let proxy = self.prefs.online_proxy.clone();
        let (tx, rx) = mpsc::channel();
        self.online_rx = Some(rx);
        self.online_status = OnlineStatus::Loading;
        self.online_message.clear();
        std::thread::spawn(move || {
            let _ = tx.send(crate::online::search(&query, &proxy));
        });
    }

    fn poll_online(&mut self, ctx: &egui::Context) {
        if let Some(started) = self.online_debounce {
            if started.elapsed() >= Duration::from_millis(600) {
                self.online_debounce = None;
                self.start_online_search();
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
        let Some(rx) = &self.online_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(tracks)) => {
                self.online_status = if tracks.is_empty() {
                    OnlineStatus::Empty
                } else {
                    OnlineStatus::Ready
                };
                self.online_results = tracks;
                self.online_rx = None;
            }
            Ok(Err(error)) => {
                self.online_status = OnlineStatus::Failed;
                self.online_message = error;
                self.online_results.clear();
                self.online_rx = None;
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
            Err(TryRecvError::Disconnected) => {
                self.online_status = OnlineStatus::Failed;
                self.online_results.clear();
                self.online_rx = None;
            }
        }
    }

    pub fn save_online_track(&mut self, track: &OnlineTrack) -> Option<i64> {
        let db = self.db.as_ref()?;
        let id = db.upsert_online(&track.to_track())?;
        self.reload_tracks();
        Some(id)
    }

    fn play_online_result(&mut self, online_id: &str) {
        let playable: Vec<OnlineTrack> = self
            .online_results
            .iter()
            .filter(|t| t.stream_url.is_some())
            .cloned()
            .collect();
        if !playable.iter().any(|t| t.id == online_id) {
            self.notify("Трек недоступен");
            return;
        }
        let mut ids = Vec::with_capacity(playable.len());
        let mut start = None;
        if let Some(db) = &self.db {
            for track in &playable {
                if let Some(row) = db.upsert_online(&track.to_track()) {
                    if track.id == online_id {
                        start = Some(ids.len());
                    }
                    ids.push(row);
                }
            }
        }
        self.reload_tracks();
        let Some(start) = start else {
            self.notify("Не удалось открыть трек");
            return;
        };
        self.play_ids(ids, start);
    }

    pub fn online_audio_path(&self, track: &Track) -> Option<PathBuf> {
        let source_id = track.source_id.as_deref()?;
        let safe: String = source_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        if safe.is_empty() {
            return None;
        }
        let ext = crate::online::audio_extension(&track.uri);
        Some(self.data_dir.join("online").join(format!("{safe}.{ext}")))
    }

    fn play_online_track(&mut self, track: Track) {
        let Some(path) = self.online_audio_path(&track) else {
            self.notify("Трек недоступен");
            return;
        };
        if path.exists() {
            if self.start_track_file(&track, &path) {
                self.mark_online_played(track.id);
                return;
            }
            let _ = std::fs::remove_file(&path);
        }
        let Some(url) = Some(track.uri.clone()).filter(|u| !u.trim().is_empty()) else {
            self.notify("Трек недоступен");
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.download_rx = Some(rx);
        self.online_pending = Some(track.id);
        self.now_playing = Some(track.id);
        self.player.stop();
        self.was_playing = false;
        self.notify("ЗАГРУЗКА ТРЕКА");
        std::thread::spawn(move || {
            let error = crate::online::download_audio(&url, &path).err();
            let _ = tx.send(DownloadMsg {
                track_id: track.id,
                path,
                error,
            });
        });
    }

    fn poll_download(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.download_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(msg) => {
                self.download_rx = None;
                self.online_pending = None;
                if let Some(error) = msg.error {
                    self.notify(error);
                    self.was_playing = false;
                    return;
                }
                if self.queue.current() != Some(msg.track_id) {
                    return;
                }
                if let Some(track) = self.track_by_id(msg.track_id).cloned() {
                    if self.start_track_file(&track, &msg.path) {
                        self.mark_online_played(track.id);
                    }
                }
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            Err(TryRecvError::Disconnected) => {
                self.download_rx = None;
                self.online_pending = None;
            }
        }
    }

    fn mark_online_played(&mut self, id: i64) {
        if let Some(db) = &self.db {
            db.mark_online_played(id);
        }
        self.refresh_online_history();
    }

    fn start_track_file(&mut self, track: &Track, path: &Path) -> bool {
        let Some(path) = path.to_str() else {
            return false;
        };
        if !self.player.play(path, track.id, track.duration_ms, 0) {
            if let Some(error) = self.player.error.clone() {
                self.notify(error);
            }
            return false;
        }
        self.now_playing = Some(track.id);
        self.was_playing = true;
        self.refresh_adaptive(track.artwork.as_deref());
        // Новый трек — снова следуем за строкой с самого начала.
        self.player_lyrics_follow = true;
        self.player_lyrics_manual_at = None;
        self.player_lyrics_prev_active = None;
        if self.lyrics_track != Some(track.id) {
            self.lyrics = None;
            self.lyrics_track = None;
            self.show_lyrics = false;
            // Если открыт экран плеера, текст нужен там сразу.
            if self.show_player {
                self.load_lyrics_for_player(track.id);
            }
        }
        true
    }

    pub fn poll_online_cover(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.cover_rx else {
            return;
        };
        match rx.try_recv() {
            Ok((url, Ok(bytes))) => {
                self.cover_rx = None;
                if let Ok(image) = image::load_from_memory(&bytes) {
                    let image = image.thumbnail(640, 640).to_rgba8();
                    let size = [image.width() as usize, image.height() as usize];
                    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
                    let handle = ctx.load_texture(
                        format!("cover::{url}"),
                        color,
                        egui::TextureOptions::LINEAR,
                    );
                    self.textures.insert(url, handle);
                }
                ctx.request_repaint();
            }
            Ok((url, Err(_))) => {
                self.cover_rx = None;
                self.textures.remove(&url);
                ctx.request_repaint();
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            Err(TryRecvError::Disconnected) => {
                self.cover_rx = None;
                ctx.request_repaint();
            }
        }
    }

    fn request_online_cover(&mut self, url: &str) -> bool {
        if self.cover_rx.is_some() {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        self.cover_rx = Some(rx);
        let url = url.to_string();
        std::thread::spawn(move || {
            let result = crate::online::fetch_bytes(&url);
            let _ = tx.send((url, result));
        });
        true
    }

    pub fn reload_playlists(&mut self) {
        if let Some(db) = &self.db {
            self.playlists = db.playlists();
        }
    }

    pub fn refresh_playlist_tracks(&mut self) {
        if let (Some(db), Some(id)) = (&self.db, self.open_playlist) {
            self.playlist_tracks = db.playlist_track_ids(id);
        } else {
            self.playlist_tracks.clear();
        }
    }

    pub fn open_playlist_by_id(&mut self, id: i64) {
        self.open_playlist = Some(id);
        self.open_album = None;
        self.tab = Tab::Library;
        self.show_settings = false;
        self.show_player = false;
        self.selection_mode = false;
        self.selected.clear();
        self.search.clear();
        self.refresh_playlist_tracks();
    }

    pub fn open_album_by_key(&mut self, key: String) {
        self.open_album = Some(key);
        self.open_playlist = None;
        self.tab = Tab::Albums;
        self.show_settings = false;
        self.show_player = false;
        self.selection_mode = false;
        self.selected.clear();
    }

    pub fn visible_library_ids(&self) -> Vec<i64> {
        let query = SearchQuery::new(&self.search);
        let ids: Vec<i64> = self
            .tracks
            .iter()
            .filter(|t| !t.is_online() && t.matches_query(&query))
            .map(|t| t.id)
            .collect();
        self.sorted_ids(&ids, self.sort_library)
    }

    pub fn visible_favorite_ids(&self) -> Vec<i64> {
        let query = SearchQuery::new(&self.fav_search);
        let ids: Vec<i64> = self
            .tracks
            .iter()
            .filter(|t| t.favorite && t.matches_query(&query))
            .map(|t| t.id)
            .collect();
        self.sorted_ids(&ids, self.sort_favorites)
    }

    pub fn visible_playlist_ids(&self) -> Vec<i64> {
        let ids: Vec<i64> = self
            .playlist_tracks
            .iter()
            .copied()
            .filter(|id| self.track_by_id(*id).is_some())
            .collect();
        if self.search.trim().is_empty() {
            self.sorted_ids(&ids, self.sort_playlist)
        } else {
            let query = SearchQuery::new(&self.search);
            let filtered: Vec<i64> = ids
                .into_iter()
                .filter(|id| {
                    self.track_by_id(*id)
                        .map(|t| t.matches_query(&query))
                        .unwrap_or(false)
                })
                .collect();
            self.sorted_ids(&filtered, self.sort_playlist)
        }
    }

    pub fn visible_album_ids(&self, key: &str) -> Vec<i64> {
        let query = SearchQuery::new(&self.search);
        let ids: Vec<i64> = self
            .tracks
            .iter()
            .filter(|t| !t.is_online() && album_key(t) == key && t.matches_query(&query))
            .map(|t| t.id)
            .collect();
        self.sorted_ids(&ids, self.sort_library)
    }

    fn sorted_ids(&self, ids: &[i64], sorting: TrackSorting) -> Vec<i64> {
        let mut list: Vec<Track> = ids
            .iter()
            .filter_map(|id| self.track_by_id(*id).cloned())
            .collect();
        sort_tracks(&mut list, sorting);
        list.into_iter().map(|t| t.id).collect()
    }

    pub fn albums(&self) -> Vec<Album> {
        let local: Vec<Track> = self
            .tracks
            .iter()
            .filter(|t| !t.is_online())
            .cloned()
            .collect();
        let mut albums = group_albums(&local);
        albums.retain(|album| !self.prefs.hidden_albums.contains(&album.key));
        albums
    }

    pub fn delete_albums(&mut self, keys: Vec<String>) {
        let mut changed = false;
        for key in keys {
            if !self.prefs.hidden_albums.contains(&key) {
                self.prefs.hidden_albums.push(key);
                changed = true;
            }
        }
        if changed {
            self.save_prefs();
            self.notify("АЛЬБОМЫ УДАЛЕНЫ");
        }
        self.selected_albums.clear();
        self.album_selection = false;
    }

    pub fn playlist(&self, id: i64) -> Option<&Playlist> {
        self.playlists.iter().find(|p| p.id == id)
    }

    pub fn play_ids(&mut self, ids: Vec<i64>, start: usize) {
        if ids.is_empty() {
            return;
        }
        self.queue.shuffle = self.prefs.shuffle;
        self.queue.repeat = Repeat::from_code(&self.prefs.repeat);
        self.queue.set(ids, start);
        self.play_current();
    }

    pub fn play_current(&mut self) {
        let Some(id) = self.queue.current() else {
            return;
        };
        let Some(track) = self.track_by_id(id).cloned() else {
            self.notify("ФАЙЛ НЕ НАЙДЕН");
            return;
        };
        if track.is_online() {
            self.play_online_track(track);
            return;
        }
        if !Path::new(&track.uri).exists() {
            self.notify("ФАЙЛ НЕ НАЙДЕН");
            return;
        }
        if self.start_track_file(&track, Path::new(&track.uri)) {
            return;
        }
    }

    pub fn restart_current(&mut self) {
        if let Some(id) = self.now_playing {
            if let Some(track) = self.track_by_id(id).cloned() {
                if track.is_online() {
                    self.play_online_track(track);
                    return;
                }
                if self.start_track_file(&track, Path::new(&track.uri)) {
                    self.was_playing = true;
                }
            }
        }
    }

    pub fn toggle_play(&mut self) {
        if self.now_playing.is_none() {
            let ids = self.visible_library_ids();
            if !ids.is_empty() {
                self.play_ids(ids, 0);
            }
            return;
        }
        if self.player.current_id.is_none() || self.player.is_empty() {
            self.restart_current();
        } else {
            self.player.toggle();
        }
    }

    pub fn advance_track(&mut self, auto: bool) {
        if auto && self.queue.repeat == Repeat::One {
            self.play_current();
            return;
        }
        let wrap = self.queue.repeat == Repeat::All;
        if self.queue.advance(wrap) {
            self.play_current();
        } else {
            self.player.stop();
            self.was_playing = false;
        }
    }

    pub fn previous_track(&mut self) {
        if self.player.position_ms() > 3000 {
            self.player.seek_ms(0);
            return;
        }
        let wrap = self.queue.repeat == Repeat::All;
        if self.queue.back(wrap) {
            self.play_current();
        } else {
            self.player.seek_ms(0);
        }
    }

    pub fn add_to_queue(&mut self, id: i64) {
        if self.queue.ids.is_empty() {
            self.play_ids(vec![id], 0);
            return;
        }
        if self.queue.ids.contains(&id) {
            self.notify("УЖЕ В ОЧЕРЕДИ");
            return;
        }
        self.queue.ids.push(id);
        self.queue.original.push(id);
        self.notify("ДОБАВИТЬ В ОЧЕРЕДЬ");
    }

    pub fn toggle_shuffle(&mut self) {
        self.prefs.shuffle = !self.prefs.shuffle;
        self.queue.set_shuffle(self.prefs.shuffle);
        self.save_prefs();
    }

    pub fn cycle_repeat(&mut self) {
        self.queue.repeat = self.queue.repeat.next();
        self.prefs.repeat = self.queue.repeat.code().to_string();
        self.save_prefs();
    }

    pub fn refresh_adaptive(&mut self, artwork: Option<&str>) {
        if self.theme.preset_id != "adaptive" {
            return;
        }
        self.theme.cover = match artwork {
            Some(path) if !path.is_empty() => {
                if let Some(cached) = self.adaptive_cache.get(path) {
                    *cached
                } else {
                    let value = adaptive_palette(path);
                    self.adaptive_cache.insert(path.to_string(), value);
                    value
                }
            }
            _ => None,
        };
    }

    pub fn apply_preset(&mut self, id: &str) {
        let Some(preset) = self.theme.all_presets().into_iter().find(|p| p.id == id) else {
            return;
        };
        self.theme.apply(&preset);
        self.prefs.preset = self.theme.preset_id.clone();
        self.prefs.palette = self.theme.base.colors();
        self.prefs.custom_presets = self.theme.custom.clone();
        self.save_prefs();
        if preset.adaptive {
            if let Some(track) = self.current_track() {
                let artwork = track.artwork.clone();
                self.refresh_adaptive(artwork.as_deref());
            }
        }
    }

    pub fn save_theme_custom(&mut self, id: Option<String>, name: String, palette: Palette) {
        let new_id = self.theme.save_custom(id, name, palette);
        self.prefs.preset = new_id;
        self.prefs.palette = self.theme.base.colors();
        self.prefs.custom_presets = self.theme.custom.clone();
        self.save_prefs();
    }

    pub fn delete_custom_theme(&mut self, id: &str) {
        self.theme.delete_custom(id);
        self.prefs.preset = self.theme.preset_id.clone();
        self.prefs.palette = self.theme.base.colors();
        self.prefs.custom_presets = self.theme.custom.clone();
        self.save_prefs();
    }

    pub fn choose_folder(&mut self) {
        let mut dialog =
            rfd::FileDialog::new().set_title(tr(self.lang, "Выберите папку с музыкой").to_string());
        if let Some(folder) = &self.prefs.folder_uri {
            dialog = dialog.set_directory(folder);
        }
        if let Some(path) = dialog.pick_folder() {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string());
            self.prefs.folder_uri = Some(path.to_string_lossy().to_string());
            self.prefs.folder_name = Some(name);
            self.prefs.onboarding_done = true;
            self.save_prefs();
            self.start_scan();
        }
    }

    /// Добавляет в библиотеку один файл, без сканирования папки.
    pub fn choose_single_track(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title(tr(self.lang, "Выберите трек").to_string())
            .add_filter("Аудио", crate::data::AUDIO_EXTENSIONS);
        if let Some(folder) = &self.prefs.folder_uri {
            dialog = dialog.set_directory(folder);
        }
        let Some(path) = dialog.pick_file() else {
            return;
        };
        if !crate::data::is_audio(&path) {
            self.notify("НЕПОДДЕРЖИВАЕМЫЙ ФОРМАТ");
            return;
        }
        let scanned = crate::data::read_scanned(&path, &self.art_dir);
        let mut added = 0usize;
        if let Some(db) = &mut self.db {
            let (new_items, _) = db.upsert_scanned(&[scanned]);
            added = new_items;
        }
        self.reload_tracks();
        if added > 0 {
            self.notify("ТРЕК ДОБАВЛЕН");
        } else {
            self.notify("ТРЕК УЖЕ В БИБЛИОТЕКЕ");
        }
    }

    pub fn start_scan(&mut self) {
        if self.scan_rx.is_some() {
            return;
        }
        let Some(folder) = self.prefs.folder_uri.clone() else {
            self.choose_folder();
            return;
        };
        let root = PathBuf::from(folder);
        if !root.exists() {
            self.notify("ПАПКА НЕ НАЙДЕНА");
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.scan_rx = Some(rx);
        self.scan_found = 0;
        let art_dir = self.art_dir.clone();
        std::thread::spawn(move || scan_folder(root, art_dir, tx));
    }

    fn poll_scan(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.scan_rx.take() else {
            return;
        };
        let mut done: Option<Vec<ScannedTrack>> = None;
        loop {
            match rx.try_recv() {
                Ok(ScanMsg::Progress(index, _path)) => self.scan_found = index,
                Ok(ScanMsg::Done(items)) => {
                    done = Some(items);
                    break;
                }
                Ok(ScanMsg::Failed(error)) => {
                    self.notify(error);
                    done = Some(Vec::new());
                    break;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    done = Some(Vec::new());
                    break;
                }
            }
        }
        match done {
            Some(items) => {
                let mut added = 0usize;
                if let Some(db) = &mut self.db {
                    let (new_items, _) = db.upsert_scanned(&items);
                    added = new_items;
                }
                self.reload_tracks();
                self.reload_playlists();
                if added > 0 {
                    self.notify(format!("ДОБАВЛЕНО ТРЕКОВ: {added}"));
                } else {
                    self.notify("СКАНИРОВАНИЕ ЗАВЕРШЕНО");
                }
                self.scan_found = 0;
            }
            None => {
                self.scan_rx = Some(rx);
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
    }

    pub fn prepare_textures(&mut self, ctx: &egui::Context) {
        let mut paths: Vec<String> = Vec::new();
        for track in &self.tracks {
            if let Some(path) = &track.artwork {
                if !path.is_empty() {
                    paths.push(path.clone());
                }
            }
        }
        for track in &self.online_results {
            if let Some(path) = &track.cover_url {
                if !path.is_empty() {
                    paths.push(path.clone());
                }
            }
        }
        for playlist in &self.playlists {
            if let Some(path) = &playlist.cover {
                if !path.is_empty() {
                    paths.push(path.clone());
                }
            }
        }
        // Обложка, выбранная в открытом редакторе плейлиста, ещё не сохранена
        // в списке плейлистов — иначе превью остаётся пустым до «Сохранить».
        if let Some(path) = self.playlist_editor.as_ref().and_then(|e| e.cover.as_ref()) {
            if !path.is_empty() {
                paths.push(path.clone());
            }
        }
        paths.sort();
        paths.dedup();
        let mut budget = 8usize;
        for path in paths {
            if budget == 0 {
                ctx.request_repaint();
                break;
            }
            if self.textures.contains_key(&path) {
                continue;
            }
            if let Some(attempt) = self.attempted_covers.get(&path) {
                if attempt.elapsed() < Duration::from_secs(30) {
                    continue;
                }
            }
            if crate::online::is_remote(&path) {
                if self.request_online_cover(&path) {
                    self.attempted_covers.insert(path.clone(), Instant::now());
                    budget -= 1;
                }
                continue;
            }
            self.attempted_covers.insert(path.clone(), Instant::now());
            budget -= 1;
            // Читаем байты и определяем формат по содержимому: у части старых
            // сетевых обложек расширение .jpg при PNG-содержимом, и image::open()
            // (который смотрит на расширение) на них падал.
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let Ok(image) = image::load_from_memory(&bytes) else {
                continue;
            };
            let image = image.thumbnail(640, 640).to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
            let handle = ctx.load_texture(
                format!("cover::{path}"),
                color,
                egui::TextureOptions::LINEAR,
            );
            self.textures.insert(path, handle);
        }
    }

    pub fn texture(&self, path: &str) -> Option<&TextureHandle> {
        self.textures.get(path)
    }

    pub fn toggle_favorite(&mut self, id: i64) {
        let Some(track) = self.tracks.iter_mut().find(|t| t.id == id) else {
            return;
        };
        track.favorite = !track.favorite;
        let favorite = track.favorite;
        if let Some(db) = &self.db {
            db.set_favorite(id, favorite);
        }
        if favorite {
            self.notify("ДОБАВЛЕНО В ИЗБРАННОЕ");
        } else {
            self.notify("УБРАНО ИЗ ИЗБРАННОГО");
        }
    }

    pub fn open_track_editor(&mut self, id: i64) {
        if let Some(track) = self.track_by_id(id) {
            self.edit_track = Some(TrackEditState {
                id,
                title: track.effective_title(),
                artist: track.effective_artist(),
                tag_title: track.title.clone(),
                tag_artist: track.artist.clone(),
            });
        }
    }

    pub fn save_track_editor(&mut self) {
        let Some(state) = self.edit_track.take() else {
            return;
        };
        let custom_title = if state.title.trim() != state.tag_title.trim() {
            Some(state.title.trim().to_string())
        } else {
            None
        };
        let custom_artist = if state.artist.trim() != state.tag_artist.trim() {
            Some(state.artist.trim().to_string())
        } else {
            None
        };
        if let Some(db) = &self.db {
            db.set_custom(state.id, custom_title.clone(), custom_artist.clone());
        }
        if let Some(track) = self.tracks.iter_mut().find(|t| t.id == state.id) {
            track.custom_title = custom_title;
            track.custom_artist = custom_artist;
        }
        if self.now_playing == Some(state.id) {
            if let Some(track) = self.track_by_id(state.id) {
                let title = track.effective_title();
                let artist = track.effective_artist();
                let _ = (title, artist);
            }
        }
        self.notify("СОХРАНЕНО");
    }

    pub fn delete_tracks(&mut self, ids: Vec<i64>) {
        if ids.is_empty() {
            return;
        }
        let removed_current = self
            .now_playing
            .map(|id| ids.contains(&id))
            .unwrap_or(false);
        for id in &ids {
            self.queue.remove(*id);
        }
        if let Some(db) = &mut self.db {
            db.delete_tracks(&ids);
        }
        self.tracks.retain(|t| !ids.contains(&t.id));
        self.playlist_tracks.retain(|id| !ids.contains(id));
        self.selected.retain(|id| !ids.contains(id));
        if removed_current {
            self.player.stop();
            self.now_playing = None;
            self.was_playing = false;
            self.show_player = false;
        } else if let Some(current) = self.queue.current() {
            self.now_playing = Some(current);
        }
        self.reload_playlists();
        self.notify("УДАЛЕНО ИЗ БИБЛИОТЕКИ");
    }

    pub fn remove_favorites(&mut self, ids: Vec<i64>) {
        if let Some(db) = &self.db {
            for id in &ids {
                db.set_favorite(*id, false);
            }
        }
        for track in self.tracks.iter_mut() {
            if ids.contains(&track.id) {
                track.favorite = false;
            }
        }
        self.selected.clear();
        self.selection_mode = false;
        self.notify("УБРАНО ИЗ ИЗБРАННОГО");
    }

    pub fn remove_from_playlist(&mut self, playlist_id: i64, ids: Vec<i64>) {
        if let Some(db) = &self.db {
            for id in &ids {
                db.remove_from_playlist(playlist_id, *id);
            }
        }
        self.playlist_tracks.retain(|id| !ids.contains(id));
        self.reload_playlists();
        self.selected.clear();
        self.selection_mode = false;
        self.notify("УБРАНО ИЗ ПЛЕЙЛИСТА");
    }

    pub fn create_playlist(&mut self, name: String, description: String, cover: Option<String>) {
        let Some(db) = &self.db else {
            return;
        };
        let id = db.create_playlist(&name, &description);
        if let Some(cover) = cover {
            db.update_playlist(id, &name, &description, Some(&cover));
        }
        self.reload_playlists();
        self.open_playlist_by_id(id);
        self.notify("ПЛЕЙЛИСТ СОЗДАН");
    }

    pub fn update_playlist(
        &mut self,
        id: i64,
        name: String,
        description: String,
        cover: Option<String>,
    ) {
        if let Some(db) = &self.db {
            db.update_playlist(id, &name, &description, cover.as_deref());
        }
        self.reload_playlists();
        self.notify("СОХРАНЕНО");
    }

    pub fn delete_playlist(&mut self, id: i64) {
        if let Some(db) = &self.db {
            db.delete_playlist(id);
        }
        if self.open_playlist == Some(id) {
            self.open_playlist = None;
            self.playlist_tracks.clear();
        }
        self.reload_playlists();
        self.notify("ПЛЕЙЛИСТ УДАЛЕН");
    }

    pub fn add_track_to_playlist(&mut self, playlist_id: i64, track_id: i64) {
        let added = self
            .db
            .as_ref()
            .map(|db| db.add_to_playlist(playlist_id, track_id))
            .unwrap_or(false);
        if added {
            self.reload_playlists();
            if self.open_playlist == Some(playlist_id) {
                self.refresh_playlist_tracks();
            }
            self.notify("ДОБАВЛЕНО В ПЛЕЙЛИСТ");
        } else {
            self.notify("УЖЕ В ПЛЕЙЛИСТЕ");
        }
        self.add_picker = None;
    }

    pub fn change_cover(&mut self, id: i64) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Выберите обложку")
            .add_filter("Изображения", &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
            .pick_file()
        else {
            return;
        };
        let Some(saved) = copy_cover(&path, &self.art_dir) else {
            self.notify("НЕ УДАЛОСЬ УСТАНОВИТЬ ОБЛОЖКУ");
            return;
        };
        if let Some(db) = &self.db {
            db.set_artwork(id, Some(saved.clone()));
        }
        if let Some(track) = self.tracks.iter_mut().find(|t| t.id == id) {
            track.artwork = Some(saved.clone());
        }
        if self.now_playing == Some(id) {
            self.refresh_adaptive(Some(&saved));
        }
        self.notify("ОБЛОЖКА ОБНОВЛЕНА");
    }

    pub fn reset_cover(&mut self, id: i64) {
        if let Some(db) = &self.db {
            db.set_artwork(id, None);
        }
        if let Some(track) = self.tracks.iter_mut().find(|t| t.id == id) {
            track.artwork = None;
        }
        if self.now_playing == Some(id) {
            self.refresh_adaptive(None);
        }
        self.notify("ОБЛОЖКА СБРОШЕНА");
    }

    pub fn show_in_folder(&mut self, id: i64) {
        let Some(track) = self.track_by_id(id) else {
            return;
        };
        let path = PathBuf::from(&track.uri);
        if !path.exists() {
            self.notify("ФАЙЛ НЕ НАЙДЕН");
            return;
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            // Explorer requires the exact form `/select,"C:\path"`; letting Rust
            // quote the whole `/select,...` token makes Explorer open the wrong
            // folder (Documents), so pass the argument raw.
            let _ = std::process::Command::new("explorer")
                .raw_arg(format!("/select,\"{}\"", path.display()))
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open")
                .arg("-R")
                .arg(&path)
                .spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if let Some(parent) = path.parent() {
                let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
            }
        }
    }

    /// Загружает текст для панели плеера, не открывая отдельное окно текста.
    pub(crate) fn load_lyrics_for_player(&mut self, id: i64) {
        // Новый трек — снова следуем за строкой с самого начала.
        self.player_lyrics_follow = true;
        self.player_lyrics_manual_at = None;
        self.player_lyrics_prev_active = None;
        let Some(track) = self.track_by_id(id).cloned() else {
            return;
        };
        self.lyrics_track = Some(id);
        self.lyrics_error = None;
        let local = if track.is_online() {
            None
        } else {
            load_lyrics(Path::new(&track.uri))
        };
        if local.is_some() {
            self.lyrics = local;
            self.lyrics_loading = false;
            return;
        }
        if let Some(cached) = self.db.as_ref().and_then(|db| db.cached_lyrics(id)) {
            self.lyrics = Some(cached);
            self.lyrics_loading = false;
            return;
        }
        self.lyrics = None;
        self.request_lyrics(id);
    }

    pub fn open_lyrics(&mut self, id: i64) {
        let Some(track) = self.track_by_id(id).cloned() else {
            return;
        };
        self.lyrics_track = Some(id);
        self.show_lyrics = true;
        self.lyrics_follow = true;
        self.lyrics_manual_at = None;
        self.lyrics_prev_active = None;
        self.lyric_quotes = self
            .db
            .as_ref()
            .map(|db| db.lyric_quotes(id))
            .unwrap_or_default();
        self.lyrics_selected.clear();
        self.lyrics_show_quotes = false;
        self.lyrics_notice = None;
        self.lyrics_error = None;
        let local = if track.is_online() {
            None
        } else {
            load_lyrics(Path::new(&track.uri))
        };
        if local.is_some() {
            self.lyrics = local;
            self.lyrics_loading = false;
            return;
        }
        if let Some(cached) = self.db.as_ref().and_then(|db| db.cached_lyrics(id)) {
            self.lyrics = Some(cached);
            self.lyrics_loading = false;
            return;
        }
        self.lyrics = None;
        self.request_lyrics(id);
    }

    pub(crate) fn request_lyrics(&mut self, id: i64) {
        let Some(track) = self.track_by_id(id).cloned() else {
            return;
        };
        let title = track.effective_title().to_string();
        let artist = track.effective_artist().to_string();
        let (tx, rx) = mpsc::channel();
        self.lyrics_rx = Some(rx);
        self.lyrics_loading = true;
        self.lyrics_error = None;
        std::thread::spawn(move || {
            let result = crate::metadata::fetch_lyrics(&title, &artist);
            let _ = tx.send((id, result));
        });
    }

    fn poll_lyrics(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.lyrics_rx else {
            return;
        };
        match rx.try_recv() {
            Ok((id, result)) => {
                self.lyrics_rx = None;
                self.lyrics_loading = false;
                match result {
                    Ok(lyrics) => {
                        if let Some(db) = &self.db {
                            db.save_lyrics(id, Some(&lyrics));
                        }
                        if self.lyrics_track == Some(id) {
                            self.lyrics = Some(lyrics);
                            self.lyrics_error = None;
                        }
                    }
                    Err(error) => {
                        if let Some(db) = &self.db {
                            db.save_lyrics(id, None);
                        }
                        if self.lyrics_track == Some(id) {
                            self.lyrics_error = Some(error);
                        }
                    }
                }
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
            Err(TryRecvError::Disconnected) => {
                self.lyrics_rx = None;
                self.lyrics_loading = false;
            }
        }
    }

    pub(crate) fn refresh_cover(&mut self, id: i64) {
        let Some(track) = self.track_by_id(id).cloned() else {
            return;
        };
        // Ручное обновление идёт своим каналом, чтобы работать параллельно
        // с пакетным обновлением обложек из настроек.
        if self.cover_manual_rx.is_some() {
            return;
        }
        let title = track.effective_title().to_string();
        let artist = track.effective_artist().to_string();
        let (tx, rx) = mpsc::channel();
        self.cover_manual_rx = Some(rx);
        self.notify("ПОИСК ОБЛОЖКИ");
        std::thread::spawn(move || {
            let result = crate::metadata::fetch_cover(&title, &artist);
            let _ = tx.send((id, result));
        });
    }

    fn poll_cover_manual(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.cover_manual_rx else {
            return;
        };
        match rx.try_recv() {
            Ok((id, result)) => {
                self.cover_manual_rx = None;
                match result {
                    Ok(bytes) => {
                        if self.store_cover(id, &bytes) {
                            self.notify("ОБЛОЖКА ОБНОВЛЕНА");
                        } else {
                            self.notify("НЕ УДАЛОСЬ ОБНОВИТЬ ОБЛОЖКУ");
                        }
                    }
                    Err(error) => self.notify(error),
                }
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
            Err(TryRecvError::Disconnected) => {
                self.cover_manual_rx = None;
            }
        }
    }

    /// Сохраняет полученную обложку трека на диск и в БД. Возвращает true при успехе.
    /// Используется и одиночным «Обновить обложку», и пакетным обновлением.
    fn store_cover(&mut self, id: i64, bytes: &[u8]) -> bool {
        // Формат определяется по содержимому: Genius/iTunes отдают PNG,
        // и если сохранить его как .jpg, image::open() не сможет прочитать файл.
        let extension = image_extension(bytes);
        let name = format!("net_{}_{}.{}", id, now_millis(), extension);
        let path = self.art_dir.join(name);
        if image::load_from_memory(bytes).is_err() {
            return false;
        }
        let saved =
            std::fs::create_dir_all(&self.art_dir).is_ok() && std::fs::write(&path, bytes).is_ok();
        if !saved {
            return false;
        }
        let value = path.to_string_lossy().to_string();
        // Старую сетевую обложку этого трека убираем, чтобы не копить файлы.
        if let Some(previous) = self
            .tracks
            .iter()
            .find(|t| t.id == id)
            .and_then(|t| t.artwork.clone())
        {
            if previous.contains("net_") && previous != value {
                self.textures.remove(&previous);
                self.attempted_covers.remove(&previous);
                let _ = std::fs::remove_file(&previous);
            }
        }
        if let Some(db) = &self.db {
            db.set_artwork(id, Some(value.clone()));
        }
        if let Some(track) = self.tracks.iter_mut().find(|t| t.id == id) {
            track.artwork = Some(value.clone());
        }
        self.textures.remove(&value);
        self.attempted_covers.remove(&value);
        if self.now_playing == Some(id) {
            self.refresh_adaptive(Some(&value));
        }
        true
    }

    /// Запускает загрузку обложки для следующего трека в пакете.
    fn start_next_batch_cover(&mut self) {
        if self.cover_refresh_rx.is_some() {
            return;
        }
        let Some(batch) = self.cover_batch.as_ref() else {
            return;
        };
        let Some(&id) = batch.ids.get(batch.index) else {
            let failed = batch.failed;
            let label = batch.label.clone();
            let total = batch.ids.len();
            self.cover_batch = None;
            if failed > 0 {
                self.notify(format!(
                    "{label}: {} / {total}, ОШИБОК: {failed}",
                    total - failed
                ));
            } else {
                self.notify(format!("{label}: {total}"));
            }
            return;
        };
        let Some(track) = self.track_by_id(id).cloned() else {
            if let Some(state) = self.cover_batch.as_mut() {
                state.index += 1;
            }
            self.start_next_batch_cover();
            return;
        };
        let title = track.effective_title().to_string();
        let artist = track.effective_artist().to_string();
        let (tx, rx) = mpsc::channel();
        self.cover_refresh_rx = Some(rx);
        std::thread::spawn(move || {
            let result = crate::metadata::fetch_cover(&title, &artist);
            let _ = tx.send((id, result));
        });
    }

    /// Возобновляет пакетное обновление обложек, если фонового запроса нет.
    pub(crate) fn resume_covers_if_idle(&mut self) {
        if self.cover_batch.is_some() && self.cover_refresh_rx.is_none() {
            self.start_next_batch_cover();
        }
    }

    pub(crate) fn update_missing_covers(&mut self) {
        if self.cover_batch.is_some() || self.cover_refresh_rx.is_some() {
            return;
        }
        // Только локальные треки без обложки: вшитые в тег не трогаем.
        let ids: Vec<i64> = self
            .tracks
            .iter()
            .filter(|t| !t.is_online())
            .filter(|t| {
                t.artwork
                    .as_deref()
                    .map(|path| path.trim().is_empty())
                    .unwrap_or(true)
            })
            .map(|t| t.id)
            .collect();
        if ids.is_empty() {
            self.notify("ПРОПУЩЕННЫХ ОБЛОЖЕК НЕТ");
            return;
        }
        self.cover_batch = Some(CoverBatch {
            ids,
            index: 0,
            failed: 0,
            label: "ОБЛОЖКИ".into(),
        });
        self.notify("ОБНОВЛЕНИЕ ОБЛОЖЕК");
        self.start_next_batch_cover();
    }

    pub(crate) fn update_all_covers(&mut self) {
        if self.cover_batch.is_some() || self.cover_refresh_rx.is_some() {
            return;
        }
        let ids: Vec<i64> = self
            .tracks
            .iter()
            .filter(|t| !t.is_online())
            .map(|t| t.id)
            .collect();
        if ids.is_empty() {
            self.notify("БИБЛИОТЕКА ПУСТА");
            return;
        }
        self.cover_batch = Some(CoverBatch {
            ids,
            index: 0,
            failed: 0,
            label: "ОБЛОЖКИ".into(),
        });
        self.notify("ОБНОВЛЕНИЕ ВСЕХ ОБЛОЖЕК");
        self.start_next_batch_cover();
    }

    /// Возвращает обложки к состоянию до обновления: убирает сетевые копии (`net_*`).
    pub(crate) fn reset_covers(&mut self) {
        if self.cover_batch.is_some() {
            self.cover_batch = None;
        }
        self.cover_refresh_rx = None;
        let mut cleared = 0usize;
        let mut ids: Vec<i64> = Vec::new();
        for track in self.tracks.iter_mut() {
            let Some(path) = track.artwork.clone() else {
                continue;
            };
            if path.contains("net_") {
                self.textures.remove(&path);
                self.attempted_covers.remove(&path);
                let _ = std::fs::remove_file(&path);
                track.artwork = None;
                ids.push(track.id);
                cleared += 1;
            }
        }
        if let Some(db) = &self.db {
            for id in ids {
                db.set_artwork(id, None);
            }
        }
        if self.now_playing.is_some() {
            let artwork = self
                .now_playing
                .and_then(|id| self.track_by_id(id))
                .and_then(|t| t.artwork.clone());
            self.refresh_adaptive(artwork.as_deref());
        }
        if cleared == 0 {
            self.notify("НЕЧЕГО СБРАСЫВАТЬ");
        } else {
            self.notify(format!("ОБЛОЖКИ СБРОШЕНЫ: {cleared}"));
        }
    }

    fn poll_cover_refresh(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.cover_refresh_rx else {
            return;
        };
        match rx.try_recv() {
            Ok((id, result)) => {
                self.cover_refresh_rx = None;
                let batch = self.cover_batch.is_some();
                match result {
                    Ok(bytes) => {
                        if !self.store_cover(id, &bytes) {
                            if let Some(state) = self.cover_batch.as_mut() {
                                state.failed += 1;
                            }
                            if !batch {
                                self.notify("НЕ УДАЛОСЬ ОБНОВИТЬ ОБЛОЖКУ");
                            }
                        } else if !batch {
                            self.notify("ОБЛОЖКА ОБНОВЛЕНА");
                        }
                    }
                    Err(error) => {
                        if let Some(state) = self.cover_batch.as_mut() {
                            state.failed += 1;
                        }
                        if !batch {
                            self.notify(error);
                        }
                    }
                }
                if batch {
                    if let Some(state) = self.cover_batch.as_mut() {
                        state.index += 1;
                    }
                    self.start_next_batch_cover();
                }
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
            Err(TryRecvError::Disconnected) => {
                self.cover_refresh_rx = None;
            }
        }
    }

    pub(crate) fn lyrics_saved_lines(&self) -> BTreeSet<i64> {
        self.lyric_quotes
            .iter()
            .flat_map(|quote| quote.lines.iter().map(|line| line.line_index))
            .collect()
    }

    pub(crate) fn lyrics_notice(&mut self, text: &str) {
        self.lyrics_notice = Some((
            Instant::now() + Duration::from_millis(1800),
            text.to_string(),
        ));
    }

    pub(crate) fn refresh_lyric_quotes(&mut self) {
        let Some(track_id) = self.lyrics_track else {
            return;
        };
        self.lyric_quotes = self
            .db
            .as_ref()
            .map(|db| db.lyric_quotes(track_id))
            .unwrap_or_default();
    }

    pub(crate) fn save_lyric_quote(&mut self, lines: Vec<QuoteLine>) {
        let Some(track_id) = self.lyrics_track else {
            return;
        };
        if let Some(db) = &self.db {
            if db.add_lyric_quote(track_id, &lines) {
                self.lyrics_notice("ДОБАВЛЕНО В ЦИТАТЫ");
            }
        }
        self.refresh_lyric_quotes();
        self.lyrics_selected.clear();
    }

    pub(crate) fn delete_lyric_quote(&mut self, quote_id: i64) {
        let Some(track_id) = self.lyrics_track else {
            return;
        };
        if let Some(db) = &self.db {
            db.delete_lyric_quote(track_id, quote_id);
        }
        self.refresh_lyric_quotes();
    }

    pub(crate) fn remove_lyric_highlights(&mut self, line_indices: Vec<i64>) {
        let Some(track_id) = self.lyrics_track else {
            return;
        };
        if let Some(db) = &self.db {
            db.delete_lyric_highlights(track_id, &line_indices);
        }
        self.refresh_lyric_quotes();
        self.lyrics_selected.clear();
        self.lyrics_notice("УБРАНО ИЗ ЦИТАТ");
    }

    pub fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.fullscreen = !self.fullscreen;
        self.prefs.fullscreen = self.fullscreen;
        self.save_prefs();
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
    }

    pub fn close_top_modal(&mut self) -> bool {
        if self.menu.is_some() {
            self.menu = None;
        } else if self.theme_editor.is_some() {
            self.theme_editor = None;
        } else if self.confirm.is_some() {
            self.confirm = None;
        } else if self.add_picker.is_some() {
            self.add_picker = None;
        } else if self.playlist_editor.is_some() {
            self.playlist_editor = None;
        } else if self.edit_track.is_some() {
            self.edit_track = None;
        } else if self.show_lyrics {
            self.show_lyrics = false;
        } else if self.show_sound {
            self.show_sound = false;
        } else {
            return false;
        }
        true
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (f11, esc, space, ctrl_o, left, right, delete) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::F11),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::O) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Delete),
            )
        });
        if f11 {
            self.toggle_fullscreen(ctx);
        }
        if ctrl_o {
            self.choose_folder();
        }
        if esc {
            if self.close_top_modal() {
            } else if self.fullscreen {
                self.toggle_fullscreen(ctx);
            } else if self.show_settings {
                self.show_settings = false;
            } else if self.show_player {
                self.show_player = false;
            } else if self.open_playlist.is_some() {
                self.open_playlist = None;
                self.playlist_tracks.clear();
            } else if self.open_album.is_some() {
                self.open_album = None;
            } else if self.selection_mode {
                self.selection_mode = false;
                self.selected.clear();
            } else if self.album_selection {
                self.album_selection = false;
                self.selected_albums.clear();
            }
        }
        if space && !ctx.wants_keyboard_input() && !self.show_lyrics {
            self.toggle_play();
        }
        if !ctx.wants_keyboard_input() {
            if left {
                let pos = self.player.position_ms() - 5000;
                self.player.seek_ms(pos.max(0));
            }
            if right {
                let pos = self.player.position_ms() + 5000;
                let target = if self.player.duration_ms > 0 {
                    pos.min(self.player.duration_ms)
                } else {
                    pos
                };
                self.player.seek_ms(target);
            }
            if delete && self.selection_mode && !self.selected.is_empty() {
                let ids: Vec<i64> = self.selected.iter().copied().collect();
                if let Some(playlist_id) = self.open_playlist {
                    self.apply_action(ctx, Action::RemoveFromPlaylistMany(playlist_id, ids));
                } else if self.tab == Tab::Favorites {
                    self.apply_action(ctx, Action::RemoveFavorites(ids));
                } else {
                    self.apply_action(ctx, Action::DeleteTracks(ids));
                }
            }
        }
    }

    /// Обрабатывает мультимедийные клавиши: кнопка на наушниках ставит
    /// трек на паузу (одиночное), включает следующий (двойное) или
    /// предыдущий (тройное).
    pub(crate) fn poll_media_keys(&mut self, ctx: &egui::Context) {
        use crate::media_keys::{MediaKey, RawKey};
        for key in crate::media_keys::poll() {
            let action = match key {
                RawKey::Next => Some(MediaKey::Next),
                RawKey::Previous => Some(MediaKey::Previous),
                RawKey::PlayPause => self.media_taps.tap(),
            };
            if let Some(action) = action {
                self.apply_media_key(action);
            }
        }
        // Одиночное нажатие отдаём, когда окно двойного истекло.
        if let Some(action) = self.media_taps.flush() {
            self.apply_media_key(action);
        }
        if let Some(wait) = self.media_taps.wait() {
            ctx.request_repaint_after(wait.max(Duration::from_millis(20)));
        }
    }

    fn apply_media_key(&mut self, key: crate::media_keys::MediaKey) {
        use crate::media_keys::MediaKey;
        match key {
            MediaKey::PlayPause => self.toggle_play(),
            MediaKey::Next => self.advance_track(false),
            MediaKey::Previous => self.previous_track(),
        }
    }

    /// Проверяет, не переключилось ли устройство вывода (вынули наушники,
    /// сменили выход в системе) и восстанавливает звук на новом устройстве
    /// с той же позиции.
    pub(crate) fn check_audio_device(&mut self) {
        let Some(position) = self.player.check_device() else {
            return;
        };
        let Some(id) = self.now_playing else {
            return;
        };
        let Some(track) = self.track_by_id(id).cloned() else {
            return;
        };
        // Для онлайн-треков путь — скачанный файл в кэше.
        let path = if track.is_online() {
            self.online_audio_path(&track)
        } else {
            Some(std::path::PathBuf::from(&track.uri))
        };
        let Some(path) = path.filter(|p| p.exists()) else {
            return;
        };
        let Some(path) = path.to_str() else {
            return;
        };
        if self.player.recover_output(path, position) {
            self.notify("АУДИОУСТРОЙСТВО ПЕРЕКЛЮЧЕНО");
        }
    }

    fn check_track_end(&mut self) {
        if self.online_pending.is_some() {
            self.was_playing = false;
            return;
        }
        let playing = self.player.is_playing();
        if self.was_playing && !playing && self.player.is_empty() {
            self.was_playing = false;
            self.advance_track(true);
        } else {
            self.was_playing = playing;
        }
    }

    pub fn apply_action(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Play(id) => {
                let ids = self.visible_library_ids();
                if let Some(index) = ids.iter().position(|t| *t == id) {
                    self.play_ids(ids, index);
                } else {
                    self.play_ids(vec![id], 0);
                }
            }
            Action::PlayIds(ids, index) => self.play_ids(ids, index),
            Action::ToggleFavorite(id) => self.toggle_favorite(id),
            Action::ToggleSelect(id) => {
                self.selection_mode = true;
                if !self.selected.remove(&id) {
                    self.selected.insert(id);
                }
                if self.selected.is_empty() {
                    self.selection_mode = false;
                }
            }
            Action::SelectAll(ids) => {
                self.selection_mode = true;
                self.selected = ids.into_iter().collect();
            }
            Action::ClearSelection => {
                self.selection_mode = false;
                self.selected.clear();
            }
            Action::ToggleAlbumSelect(key) => {
                self.album_selection = true;
                if !self.selected_albums.remove(&key) {
                    self.selected_albums.insert(key);
                }
                if self.selected_albums.is_empty() {
                    self.album_selection = false;
                }
            }
            Action::SelectAllAlbums(keys) => {
                self.album_selection = true;
                self.selected_albums = keys.into_iter().collect();
            }
            Action::ClearAlbumSelection => {
                self.album_selection = false;
                self.selected_albums.clear();
            }
            Action::DeleteAlbums(keys) => {
                self.confirm = Some(Confirm {
                    title: "УДАЛИТЬ АЛЬБОМЫ".into(),
                    message:
                        "ТРЕКИ ОСТАНУТСЯ В БИБЛИОТЕКЕ, АЛЬБОМЫ НЕ ВОССТАНОВЯТСЯ ПРИ СКАНИРОВАНИИ"
                            .into(),
                    label: "УДАЛИТЬ".into(),
                    kind: ConfirmKind::DeleteAlbums(keys),
                });
            }
            Action::OpenMenu(id, pos) => {
                self.menu = Some(MenuState { track_id: id, pos });
            }
            Action::OpenAlbum(key) => self.open_album_by_key(key),
            Action::OpenPlaylist(id) => self.open_playlist_by_id(id),
            Action::SetTab(tab) => {
                self.tab = tab;
                self.open_playlist = None;
                self.open_album = None;
                self.show_settings = false;
                self.show_player = false;
                self.selection_mode = false;
                self.selected.clear();
                self.playlist_tracks.clear();
            }
            Action::OpenSettings => {
                self.show_settings = true;
                self.show_player = false;
            }
            Action::OpenPlayer => {
                if let Some(id) = self.now_playing {
                    self.show_player = true;
                    // Всегда начинаем со следования за строкой.
                    self.player_lyrics_follow = true;
                    self.player_lyrics_manual_at = None;
                    self.player_lyrics_prev_active = None;
                    // Текст нужен на экране плеера сразу — подгружаем его,
                    // чтобы панель справа не оставалась пустой.
                    if self.lyrics_track != Some(id) || self.lyrics.is_none() {
                        self.load_lyrics_for_player(id);
                    }
                }
            }
            Action::ClosePlayer => self.show_player = false,
            Action::Back => {
                if self.show_settings {
                    self.show_settings = false;
                } else if self.open_playlist.is_some() {
                    self.open_playlist = None;
                    self.playlist_tracks.clear();
                } else if self.open_album.is_some() {
                    self.open_album = None;
                } else if self.tab != Tab::Library {
                    self.tab = Tab::Library;
                }
            }
            Action::Scan => self.start_scan(),
            Action::ChooseFolder => self.choose_folder(),
            Action::ChooseTrack => self.choose_single_track(),
            Action::UpdateMissingCovers => self.update_missing_covers(),
            Action::UpdateAllCovers => self.update_all_covers(),
            Action::ResetCovers => self.reset_covers(),
            Action::NewPlaylist => {
                self.playlist_editor = Some(PlaylistEditor {
                    id: None,
                    name: String::new(),
                    description: String::new(),
                    cover: None,
                });
            }
            Action::EditPlaylist(id) => {
                if let Some(playlist) = self.playlist(id) {
                    self.playlist_editor = Some(PlaylistEditor {
                        id: Some(id),
                        name: playlist.name.clone(),
                        description: playlist.description.clone(),
                        cover: playlist.cover.clone(),
                    });
                }
            }
            Action::DeletePlaylist(id) => {
                self.confirm = Some(Confirm {
                    title: "УДАЛИТЬ ПЛЕЙЛИСТ".into(),
                    message: "ФАЙЛЫ НА ДИСКЕ НЕ УДАЛЯЮТСЯ".into(),
                    label: "УДАЛИТЬ".into(),
                    kind: ConfirmKind::DeletePlaylist(id),
                });
            }
            Action::RemoveFromPlaylist(playlist_id, track_id) => {
                self.remove_from_playlist(playlist_id, vec![track_id]);
            }
            Action::AddToPlaylist(id) => {
                self.add_picker = Some(AddPicker {
                    track_id: Some(id),
                    playlist_id: self.open_playlist,
                    search: String::new(),
                });
            }
            Action::AddTracksToPlaylist(playlist_id) => {
                self.add_picker = Some(AddPicker {
                    track_id: None,
                    playlist_id: Some(playlist_id),
                    search: String::new(),
                });
            }
            Action::ClearPickerSearch => {
                self.search.clear();
                self.fav_search.clear();
                self.album_search.clear();
            }
            Action::DeleteTracks(ids) => {
                if !ids.is_empty() {
                    self.confirm = Some(Confirm {
                        title: "УДАЛИТЬ ИЗ БИБЛИОТЕКИ".into(),
                        message: format!(
                            "{}\n{}",
                            ids.len(),
                            tr(self.lang, "ФАЙЛЫ НА ДИСКЕ НЕ УДАЛЯЮТСЯ")
                        ),
                        label: "УДАЛИТЬ".into(),
                        kind: ConfirmKind::DeleteTracks(ids),
                    });
                }
            }
            Action::RemoveFavorites(ids) => {
                if !ids.is_empty() {
                    self.confirm = Some(Confirm {
                        title: "УБРАТЬ ИЗ ИЗБРАННОГО".into(),
                        message: format!("{}", ids.len()),
                        label: "УБРАТЬ ИЗ ИЗБРАННОГО".into(),
                        kind: ConfirmKind::RemoveFavorites(ids),
                    });
                }
            }
            Action::RemoveFromPlaylistMany(playlist_id, ids) => {
                if !ids.is_empty() {
                    self.confirm = Some(Confirm {
                        title: "УБРАТЬ ИЗ ПЛЕЙЛИСТА".into(),
                        message: format!("{}", ids.len()),
                        label: "УБРАТЬ ИЗ ПЛЕЙЛИСТА".into(),
                        kind: ConfirmKind::RemoveFromPlaylist(playlist_id, ids),
                    });
                }
            }
            Action::CloseLyrics => self.show_lyrics = false,
            Action::OpenSettingsPage(page) => {
                self.settings_page = page;
                self.show_settings = true;
                self.show_player = false;
            }
            Action::ToggleFullscreen => self.toggle_fullscreen(ctx),
            Action::SetTrackCover(id, path) => {
                if let Some(db) = &self.db {
                    db.set_artwork(id, Some(path.clone()));
                }
                if let Some(track) = self.tracks.iter_mut().find(|t| t.id == id) {
                    track.artwork = Some(path.clone());
                }
                self.attempted_covers.remove(&path);
                if self.now_playing == Some(id) {
                    self.refresh_adaptive(Some(&path));
                }
                self.notify("ОБЛОЖКА ОБНОВЛЕНА");
            }
            Action::ClearTrackCover(id) => {
                if let Some(db) = &self.db {
                    db.set_artwork(id, None);
                }
                if let Some(track) = self.tracks.iter_mut().find(|t| t.id == id) {
                    track.artwork = None;
                }
                if self.now_playing == Some(id) {
                    self.refresh_adaptive(None);
                }
                self.notify("ОБЛОЖКА СБРОШЕНА");
            }
            Action::SetPlaylistCover(path) => {
                if let Some(editor) = &mut self.playlist_editor {
                    editor.cover = Some(path);
                }
            }
            Action::RefreshLyrics(id) => {
                if self.lyrics_track != Some(id) {
                    self.open_lyrics(id);
                    self.request_lyrics(id);
                } else {
                    self.lyrics = None;
                    self.request_lyrics(id);
                }
            }
            Action::SaveLyricsSelection(_) => {}
            Action::SeekFraction(fraction) => {
                let duration = self.player.duration_ms;
                if duration > 0 {
                    self.player
                        .seek_ms((fraction.clamp(0.0, 1.0) as f64 * duration as f64) as i64);
                }
            }
            Action::SeekTo(position) => self.player.seek_ms(position.max(0)),
            Action::ClearQueue => {
                self.player.stop();
                self.queue.ids.clear();
                self.queue.original.clear();
                self.queue.index = 0;
                self.now_playing = None;
                self.show_player = false;
                self.was_playing = false;
            }
            Action::DeleteTheme(id) => {
                self.confirm = Some(Confirm {
                    title: "УДАЛИТЬ ТЕМУ".into(),
                    message: "ВЫ ДЕЙСТВИТЕЛЬНО ХОТИТЕ УДАЛИТЬ ТЕМУ?".into(),
                    label: "УДАЛИТЬ".into(),
                    kind: ConfirmKind::DeleteTheme(id),
                });
            }
            Action::AddTrackToPlaylist(playlist_id, track_id) => {
                let added = self
                    .db
                    .as_ref()
                    .map(|db| db.add_to_playlist(playlist_id, track_id))
                    .unwrap_or(false);
                if added {
                    self.reload_playlists();
                    if self.open_playlist == Some(playlist_id) {
                        self.refresh_playlist_tracks();
                    }
                    self.notify("ДОБАВЛЕНО В ПЛЕЙЛИСТ");
                } else {
                    self.notify("УЖЕ В ПЛЕЙЛИСТЕ");
                }
            }
            Action::AddPlaylistTrack(playlist_id, track_id) => {
                self.add_track_to_playlist(playlist_id, track_id);
            }
            Action::EditTrack(id) => self.open_track_editor(id),
            Action::ShareTrack(id) => self.show_in_folder(id),
            Action::ChangeCover(id) => self.change_cover(id),
            Action::RefreshCover(id) => self.refresh_cover(id),
            Action::ResetCover(id) => self.reset_cover(id),
            Action::DeleteTrack(id) => {
                self.confirm = Some(Confirm {
                    title: "УДАЛИТЬ ИЗ БИБЛИОТЕКИ".into(),
                    message: self
                        .track_by_id(id)
                        .map(|t| t.effective_title())
                        .unwrap_or_default(),
                    label: "УДАЛИТЬ".into(),
                    kind: ConfirmKind::DeleteTracks(vec![id]),
                });
            }
            Action::AddToQueue(id) => self.add_to_queue(id),
            Action::ApplyPreset(id) => self.apply_preset(&id),
            Action::PlayAll(ids) => {
                if !ids.is_empty() {
                    self.play_ids(ids, 0);
                }
            }
            Action::DeleteAlbum(key) => {
                self.confirm = Some(Confirm {
                    title: "УДАЛИТЬ АЛЬБОМ".into(),
                    message:
                        "ТРЕКИ ОСТАНУТСЯ В БИБЛИОТЕКЕ, АЛЬБОМ НЕ ВОССТАНОВИТСЯ ПРИ СКАНИРОВАНИИ"
                            .into(),
                    label: "УДАЛИТЬ".into(),
                    kind: ConfirmKind::DeleteAlbums(vec![key]),
                });
            }
            Action::ExportThemes => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title(tr(self.lang, "Экспорт тем").to_string())
                    .set_file_name("pixtone-themes.txt")
                    .add_filter("Темы PIXTONE", &["txt", "json"])
                    .save_file()
                {
                    match std::fs::write(&path, self.theme.export_json()) {
                        Ok(_) => self.notify("ТЕМЫ ЭКСПОРТИРОВАНЫ"),
                        Err(_) => self.notify("НЕ УДАЛОСЬ ЭКСПОРТИРОВАТЬ"),
                    }
                }
            }
            Action::ImportThemes => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title(tr(self.lang, "Импорт тем").to_string())
                    .add_filter("Темы PIXTONE", &["txt", "json"])
                    .pick_file()
                {
                    if let Ok(text) = std::fs::read_to_string(path) {
                        // Сначала канонический JSON (pixtone-themes.txt), затем
                        // старый текстовый формат с блоками THEME.
                        let result = self
                            .theme
                            .import_json(&text)
                            .or_else(|_| self.theme.import_text(&text));
                        match result {
                            Ok((added, skipped)) => {
                                self.prefs.custom_presets = self.theme.custom.clone();
                                self.save_prefs();
                                self.notify(format!(
                                    "ИМПОРТ: ДОБАВЛЕНО {added}, ПРОПУЩЕНО {skipped}"
                                ));
                            }
                            Err(error) => self.notify(error),
                        }
                    }
                }
            }
            Action::SaveSound => {
                self.prefs.fx_speed = self.player.speed;
                self.prefs.volume = self.player.volume;
                self.save_prefs();
            }
            Action::ToggleSound => self.show_sound = !self.show_sound,
            Action::ToggleLyrics => {
                if let Some(id) = self.now_playing {
                    self.open_lyrics(id);
                }
            }
            Action::OpenLyrics(id) => self.open_lyrics(id),
            Action::OnlineSearch => {
                self.online_debounce = None;
                self.start_online_search();
            }
            Action::OnlinePlay(id) => self.play_online_result(&id),
            Action::OnlineFavorite(id) => {
                let Some(track) = self.online_results.iter().find(|t| t.id == id).cloned() else {
                    return;
                };
                if track.stream_url.is_none() {
                    self.notify("Трек недоступен");
                    return;
                }
                if let Some(row) = self.save_online_track(&track) {
                    self.toggle_favorite(row);
                }
            }
            Action::OnlineQueue(id) => {
                let Some(track) = self.online_results.iter().find(|t| t.id == id).cloned() else {
                    return;
                };
                if track.stream_url.is_none() {
                    self.notify("Трек недоступен");
                    return;
                }
                if let Some(row) = self.save_online_track(&track) {
                    self.add_to_queue(row);
                    self.notify("Добавлено в очередь");
                }
            }
            Action::OnlineAddToPlaylist(id) => {
                let Some(track) = self.online_results.iter().find(|t| t.id == id).cloned() else {
                    return;
                };
                if track.stream_url.is_none() {
                    self.notify("Трек недоступен");
                    return;
                }
                if let Some(row) = self.save_online_track(&track) {
                    self.add_picker = Some(AddPicker {
                        track_id: Some(row),
                        playlist_id: None,
                        search: String::new(),
                    });
                }
            }
            Action::OnlineRemoveHistory(id) => {
                if let Some(db) = &self.db {
                    db.clear_online_played(id);
                }
                self.reload_tracks();
                self.notify("Удалено из истории");
            }
        }
        ctx.request_repaint();
    }
}

impl eframe::App for PixtonApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.fonts_dirty {
            self.fonts_dirty = false;
            crate::install_fonts(ctx);
        }
        self.apply_style(ctx);
        if !self.booted {
            self.booted = true;
            if self.fullscreen {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            }
        }
        self.poll_scan(ctx);
        self.poll_online(ctx);
        self.poll_download(ctx);
        self.poll_online_cover(ctx);
        self.poll_lyrics(ctx);
        self.poll_cover_refresh(ctx);
        self.poll_cover_manual(ctx);
        self.handle_shortcuts(ctx);
        self.poll_media_keys(ctx);
        self.check_audio_device();
        self.check_track_end();
        self.prepare_textures(ctx);

        if !self.prefs.onboarding_done {
            self.onboarding(ctx);
        } else if ctx.screen_rect().width() < 620.0 {
            self.compact_ui(ctx);
        } else if self.show_player {
            self.player_screen(ctx);
        } else {
            self.main_screen(ctx);
        }

        self.settings_window(ctx);
        self.menu_popup(ctx);
        self.dialogs(ctx);
        crate::widgets::license_window(ctx, &self.pal(), &self.fam(FontPurpose::Display));
        // Окно текста могли закрыть в этом кадре — тогда возвращаемся
        // к прерванному обновлению обложек с того же места.
        self.resume_covers_if_idle();
        self.toast_ui(ctx);

        if self.player.is_playing()
            || self.scan_rx.is_some()
            || self.online_rx.is_some()
            || self.online_pending.is_some()
            || !self.toasts.is_empty()
            || self.show_player
        {
            ctx.request_repaint_after(Duration::from_millis(200));
        } else if self.now_playing.is_some() {
            // Даже в простое просыпаемся, чтобы заметить смену аудиоустройства
            // (вынули наушники) и перевести звук на динамики.
            ctx.request_repaint_after(Duration::from_millis(700));
        }
    }
}

/// Формат картинки по её сигнатуре: расширение обязано соответствовать содержимому,
/// иначе image::open() (формат определяется по расширению) не сможет декодировать файл.
fn image_extension(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG") {
        "png"
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        "jpg"
    } else if bytes.starts_with(b"GIF8") {
        "gif"
    } else if bytes.len() > 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        "jpg"
    }
}
