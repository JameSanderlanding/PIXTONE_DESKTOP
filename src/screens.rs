use crate::app::{Action, FontPurpose, OnlineStatus, PixtonApp, Repeat, Tab};
use crate::data::*;
use crate::i18n::{tr, Lang};
use crate::online::OnlineTrack;
use crate::theme::Palette;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureHandle, Ui, Vec2,
};
use std::path::PathBuf;

pub(crate) struct RowStyle {
    pub palette: Palette,
    pub lang: Lang,
    pub playing_id: Option<i64>,
    pub selection_mode: bool,
    pub show_album: bool,
    pub font_body: FontFamily,
    pub font_display: FontFamily,
}

pub(crate) struct CardStyle {
    pub palette: Palette,
    pub lang: Lang,
    pub font_body: FontFamily,
    pub font_display: FontFamily,
}

pub(crate) fn title_text(lang: Lang, key: &str) -> String {
    spaced(&tr(lang, key).to_uppercase())
}

pub(crate) fn text_clipped(
    painter: &egui::Painter,
    rect: Rect,
    text: &str,
    font: FontId,
    color: Color32,
) {
    if rect.width() <= 1.0 {
        return;
    }
    let galley = painter.layout_no_wrap(text.to_string(), font, color);
    painter.with_clip_rect(rect).galley(
        Pos2::new(rect.left(), rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
}

pub(crate) fn search_field(
    ui: &mut Ui,
    value: &mut String,
    hint: &str,
    palette: &Palette,
    width: f32,
) -> egui::Response {
    let frame = egui::Frame::none()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .inner_margin(Margin::symmetric(10.0, 6.0));
    frame
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                icon_painter(ui.painter(), rect, Icon::Search, palette.dim);
                ui.add_sized(
                    [width.max(70.0) - 36.0, 20.0],
                    egui::TextEdit::singleline(value)
                        .frame(false)
                        .hint_text(RichText::new(hint).size(12.0).color(palette.dim)),
                )
            })
            .inner
        })
        .inner
}

/// Поле поиска с кнопкой очистки: крестик появляется при вводе и всегда
/// окрашен в акцентный цвет, его высота равна высоте поля.
pub(crate) fn search_field_with_clear(
    ui: &mut Ui,
    value: &mut String,
    hint: &str,
    palette: &Palette,
    width: f32,
) {
    let frame = egui::Frame::none()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .inner_margin(Margin::symmetric(10.0, 6.0));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
            icon_painter(ui.painter(), icon_rect, Icon::Search, palette.dim);
            ui.add_sized(
                [width.max(70.0) - 60.0, 20.0],
                egui::TextEdit::singleline(value)
                    .frame(false)
                    .hint_text(RichText::new(hint).size(12.0).color(palette.dim)),
            );
            if !value.is_empty() {
                // Крестик на всю высоту поля, акцентный по умолчанию.
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 1.0, palette.surface_high);
                }
                icon_painter(ui.painter(), rect.shrink(7.0), Icon::Close, palette.accent);
                if response.clicked() {
                    value.clear();
                }
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        });
    });
}

/// Кнопка создания плейлиста: кружок с плюсом. Тусклая, при наведении — акцентная.
fn add_playlist_icon(ui: &mut Ui, size: f32, palette: &Palette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let color = if response.hovered() {
        palette.accent
    } else {
        palette.dim
    };
    icon_painter(ui.painter(), rect, Icon::PlusCircle, color);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn nav_item(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    active: bool,
    palette: &Palette,
    family: &FontFamily,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    let fill = if active {
        palette.surface_high
    } else if response.hovered() {
        palette.surface
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 1.0, fill);
    if active {
        let bar = Rect::from_min_size(rect.left_top(), Vec2::new(2.0, rect.height()));
        ui.painter().rect_filled(bar, 0.0, palette.accent);
    }
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 18.0, rect.center().y),
        Vec2::splat(14.0),
    );
    icon_painter(
        ui.painter(),
        icon_rect,
        icon,
        if active { palette.accent } else { palette.gray },
    );
    let font = FontId::new(12.0, family.clone());
    text_clipped(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(rect.left() + 34.0, rect.top()),
            Pos2::new(rect.right() - 6.0, rect.bottom()),
        ),
        label,
        font,
        if active { palette.text } else { palette.gray },
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn cover_button(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    size: f32,
    palette: &Palette,
    seed: u64,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    draw_cover(ui.painter(), rect, texture, palette, seed);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn seed_for(track: &Track) -> u64 {
    track.id as u64 ^ track.effective_title().len() as u64
}

pub(crate) fn draw_track_row(
    ui: &mut Ui,
    track: &Track,
    index: usize,
    visible_ids: &[i64],
    textures: &std::collections::HashMap<String, TextureHandle>,
    style: &RowStyle,
    selected: bool,
    actions: &mut Vec<Action>,
) {
    let p = style.palette;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::click());
    let pointer = ui.input(|i| i.pointer.interact_pos());
    // Иконки сердечка и меню — отдельные виджеты поверх строки, из-за них
    // response.hovered() гаснет. Поэтому подсветку держим по позиции курсора.
    let row_hovered = response.hovered() || pointer.map(|pos| rect.contains(pos)).unwrap_or(false);
    let playing = style.playing_id == Some(track.id);
    if selected {
        ui.painter().rect_filled(rect, 0.0, p.surface_high);
    } else if row_hovered {
        ui.painter().rect_filled(rect, 0.0, p.surface);
    }
    if playing {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(2.0, rect.height())),
            0.0,
            p.accent,
        );
    }
    let painter = ui.painter_at(rect);
    let left = rect.left() + 10.0;
    if style.selection_mode {
        let check =
            Rect::from_center_size(Pos2::new(left + 12.0, rect.center().y), Vec2::splat(15.0));
        painter.rect_stroke(
            check,
            1.0,
            Stroke::new(1.0_f32, if selected { p.accent } else { p.dim }),
        );
        if selected {
            icon_painter(&painter, check.shrink(2.0), Icon::Check, p.accent);
        }
    } else {
        painter.text(
            Pos2::new(left + 12.0, rect.center().y),
            Align2::CENTER_CENTER,
            format!("{:02}", index + 1),
            FontId::new(10.0, style.font_display.clone()),
            if playing { p.accent } else { p.dim },
        );
    }

    let cover_rect = Rect::from_min_size(
        Pos2::new(left + 30.0, rect.center().y - 17.0),
        Vec2::splat(34.0),
    );
    draw_cover(
        &painter,
        cover_rect,
        track.artwork.as_deref().and_then(|path| textures.get(path)),
        &p,
        seed_for(track),
    );

    let right = rect.right() - 10.0;
    let more_rect =
        Rect::from_center_size(Pos2::new(right - 12.0, rect.center().y), Vec2::splat(26.0));
    let heart_rect =
        Rect::from_center_size(Pos2::new(right - 44.0, rect.center().y), Vec2::splat(26.0));
    let duration_right = if rect.width() > 520.0 {
        right - 66.0
    } else {
        right - 60.0
    };

    let mut album_left = duration_right;
    if style.show_album && rect.width() > 760.0 {
        album_left = duration_right - 180.0;
        text_clipped(
            &painter,
            Rect::from_min_max(
                Pos2::new(album_left, rect.top() + 16.0),
                Pos2::new(duration_right - 10.0, rect.bottom() - 10.0),
            ),
            &track.album,
            FontId::new(11.0, style.font_body.clone()),
            p.dim,
        );
    }
    if rect.width() > 460.0 {
        let galley = painter.layout_no_wrap(
            format_duration(track.duration_ms),
            FontId::new(10.0, style.font_display.clone()),
            p.dim,
        );
        painter.galley(
            Pos2::new(
                duration_right - galley.size().x,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            p.dim,
        );
    }

    let text_left = left + 74.0;
    let text_right = (album_left - 12.0).max(text_left + 40.0);
    text_clipped(
        &painter,
        Rect::from_min_max(
            Pos2::new(text_left, rect.top() + 10.0),
            Pos2::new(text_right, rect.top() + 30.0),
        ),
        &track.effective_title(),
        FontId::new(13.5, style.font_body.clone()),
        if playing { p.accent } else { p.text },
    );
    let artist = track.effective_artist();
    let artist = if artist.is_empty() {
        tr(style.lang, "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ").to_string()
    } else {
        artist
    };
    text_clipped(
        &painter,
        Rect::from_min_max(
            Pos2::new(text_left, rect.top() + 29.0),
            Pos2::new(text_right, rect.bottom() - 7.0),
        ),
        &artist,
        FontId::new(10.5, style.font_body.clone()),
        p.gray,
    );

    if track.favorite || row_hovered {
        icon_painter(
            &painter,
            heart_rect.shrink(6.0),
            Icon::Heart,
            if track.favorite { p.accent } else { p.dim },
        );
    }
    if row_hovered || style.selection_mode {
        icon_painter(&painter, more_rect.shrink(6.0), Icon::More, p.gray);
    }

    let heart_resp = ui.interact(
        heart_rect,
        ui.make_persistent_id(("fav", track.id)),
        Sense::click(),
    );
    let more_resp = ui.interact(
        more_rect,
        ui.make_persistent_id(("more", track.id)),
        Sense::click(),
    );
    if heart_resp.clicked() {
        actions.push(Action::ToggleFavorite(track.id));
    }
    if more_resp.clicked() {
        let pos = Pos2::new(
            more_rect.left().min(rect.right() - 230.0),
            more_rect.bottom() + 2.0,
        );
        actions.push(Action::OpenMenu(track.id, pos));
    }
    if response.secondary_clicked() {
        if let Some(pos) = pointer {
            actions.push(Action::OpenMenu(track.id, pos));
        }
    }
    let on_controls = pointer
        .map(|pos| heart_rect.contains(pos) || more_rect.contains(pos))
        .unwrap_or(false);
    if response.clicked() && !on_controls {
        if style.selection_mode {
            actions.push(Action::ToggleSelect(track.id));
        } else if let Some(index) = visible_ids.iter().position(|id| *id == track.id) {
            actions.push(Action::PlayIds(visible_ids.to_vec(), index));
        }
    }
    if heart_resp.hovered() || more_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

impl PixtonApp {
    pub(crate) fn main_screen(&mut self, ctx: &egui::Context) {
        let palette = self.pal();
        egui::SidePanel::left("sidebar")
            .exact_width(216.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(palette.surface)
                    .inner_margin(Margin::symmetric(14.0, 18.0))
                    .stroke(Stroke::new(1.0_f32, palette.line)),
            )
            .show(ctx, |ui| self.sidebar(ui));

        if self.now_playing.is_some() {
            egui::TopBottomPanel::bottom("mini_player")
                .exact_height(84.0)
                .resizable(false)
                .frame(
                    egui::Frame::none()
                        .fill(palette.surface)
                        .inner_margin(Margin::symmetric(18.0, 8.0))
                        .stroke(Stroke::new(1.0_f32, palette.line)),
                )
                .show(ctx, |ui| self.bottom_bar(ui));
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(palette.background)
                    .inner_margin(Margin::symmetric(26.0, 18.0)),
            )
            .show(ctx, |ui| match self.tab {
                Tab::Library => self.library_screen(ui),
                Tab::Albums => self.albums_screen(ui),
                Tab::Favorites => self.favorites_screen(ui),
            });
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let lang = self.lang;
        let brand = self.fam(FontPurpose::Brand);
        let body = self.fam(FontPurpose::Body);
        ui.label(
            RichText::new(spaced("PIXTONE"))
                .font(FontId::new(20.0, brand.clone()))
                .color(p.text),
        );
        ui.label(
            RichText::new(spaced(&tr(lang, "ЛИЧНЫЙ ПЛЕЕР").to_uppercase()))
                .size(8.0)
                .color(p.dim),
        );
        ui.add_space(18.0);

        let mut actions = Vec::new();
        if nav_item(
            ui,
            Icon::List,
            &tr(lang, "БИБЛИОТЕКА"),
            self.tab == Tab::Library && self.open_playlist.is_none(),
            &p,
            &body,
        )
        .clicked()
        {
            actions.push(Action::SetTab(Tab::Library));
        }
        if nav_item(
            ui,
            Icon::Note,
            &tr(lang, "АЛЬБОМЫ"),
            self.tab == Tab::Albums,
            &p,
            &body,
        )
        .clicked()
        {
            actions.push(Action::SetTab(Tab::Albums));
        }
        if nav_item(
            ui,
            Icon::Heart,
            &tr(lang, "ИЗБРАННОЕ"),
            self.tab == Tab::Favorites,
            &p,
            &body,
        )
        .clicked()
        {
            actions.push(Action::SetTab(Tab::Favorites));
        }
        ui.add_space(4.0);
        if nav_item(
            ui,
            Icon::Settings,
            &tr(lang, "НАСТРОЙКИ"),
            self.show_settings,
            &p,
            &body,
        )
        .clicked()
        {
            actions.push(Action::OpenSettings);
        }

        // Выровнено по левому краю — как строка «ЛИЧНЫЙ ПЛЕЕР» под брендом.
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            ui.label(RichText::new("PIXTONE 2.1.1").size(9.0).color(p.dim));
        });

        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    fn bottom_bar(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);
        let Some(track) = self.current_track().cloned() else {
            return;
        };
        let playing = self.player.is_playing();
        let texture = track
            .artwork
            .as_deref()
            .and_then(|path| self.texture(path))
            .cloned();
        let progress = if self.player.duration_ms > 0 {
            self.player.position_ms() as f32 / self.player.duration_ms as f32
        } else {
            0.0
        };
        let width = ui.available_width();
        let text_width = if width > 1100.0 {
            240.0
        } else if width > 860.0 {
            190.0
        } else {
            140.0
        };
        let bar_width = ((width - 558.0 - text_width) / 3.0).max(60.0);

        let row = ui.horizontal(|ui| {
            let start_x = ui.cursor().left();

            // Левая группа: обложка и информация о треке у левого края.
            let cover = cover_button(ui, texture.as_ref(), 56.0, &p, seed_for(&track));
            if cover.clicked() {
                self.show_player = true;
            }
            ui.add_space(4.0);
            let title = track.effective_title().to_string();
            let now = ui.ctx().input(|i| i.time);
            let key = format!("{}|{:.0}", title, text_width);
            if self.marquee_key != key {
                self.marquee_key = key;
                self.marquee_t0 = now;
            }
            let elapsed = (now - self.marquee_t0).max(0.0);
            ui.allocate_ui_with_layout(
                Vec2::new(text_width, 56.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.add_space(6.0);
                    let (title_rect, _) =
                        ui.allocate_exact_size(Vec2::new(text_width, 18.0), Sense::hover());
                    let galley = ui.painter().layout_no_wrap(
                        title.clone(),
                        FontId::new(13.0, body.clone()),
                        p.text,
                    );
                    let overflow = (galley.size().x - text_width).max(0.0);
                    let mut offset = 0.0;
                    if overflow > 1.0 {
                        let speed = 22.5_f32;
                        let pause = 1.2_f32;
                        let dur = overflow / speed;
                        let cycle = 2.0 * (pause + dur);
                        let phase = (elapsed as f32) % cycle;
                        if phase < pause {
                            offset = 0.0;
                        } else if phase < pause + dur {
                            offset = (phase - pause) * speed;
                        } else if phase < 2.0 * pause + dur {
                            offset = overflow;
                        } else {
                            offset = overflow - (phase - (2.0 * pause + dur)) * speed;
                        }
                        ui.ctx().request_repaint();
                    }
                    ui.painter().with_clip_rect(title_rect).galley(
                        Pos2::new(title_rect.left() - offset, title_rect.top()),
                        galley,
                        p.text,
                    );
                    let artist = track.effective_artist();
                    ui.add(
                        egui::Label::new(
                            RichText::new(if artist.is_empty() {
                                tr(lang, "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ").to_string()
                            } else {
                                artist
                            })
                            .size(10.0)
                            .color(p.gray),
                        )
                        .truncate(),
                    );
                },
            );

            // Центральная группа (управление и прогресс) — по центру панели.
            let after_left = ui.cursor().left();
            let center_width = if self.mini_center_width > 0.5 {
                self.mini_center_width
            } else {
                520.0
            };
            let center_start = start_x + ((width - center_width) * 0.5).max(0.0);
            ui.add_space((center_start - after_left).max(16.0));
            let center_begin = ui.cursor().left();

            // Перемешивание и повтор списка — слева от кнопки «предыдущий трек».
            if icon_button(
                ui,
                Icon::Shuffle,
                30.0,
                &p,
                if self.queue.shuffle { p.accent } else { p.gray },
                None,
                self.queue.shuffle,
            )
            .clicked()
            {
                self.toggle_shuffle();
            }
            ui.add_space(2.0);
            // Повтор списка — слева от кнопки «предыдущий трек».
            let repeat_icon = if self.queue.repeat == Repeat::One {
                Icon::RepeatOne
            } else {
                Icon::Repeat
            };
            if icon_button(
                ui,
                repeat_icon,
                30.0,
                &p,
                if self.queue.repeat == Repeat::Off {
                    p.gray
                } else {
                    p.accent
                },
                None,
                self.queue.repeat != Repeat::Off,
            )
            .clicked()
            {
                self.cycle_repeat();
            }
            ui.add_space(2.0);
            if icon_button(ui, Icon::Previous, 34.0, &p, p.text, None, false).clicked() {
                self.previous_track();
            }
            let play_bg = Some(p.accent);
            if icon_button(
                ui,
                if playing { Icon::Pause } else { Icon::Play },
                38.0,
                &p,
                p.background,
                play_bg,
                false,
            )
            .clicked()
            {
                self.toggle_play();
            }
            if icon_button(ui, Icon::Next, 34.0, &p, p.text, None, false).clicked() {
                self.advance_track(false);
            }
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                Vec2::new(bar_width, 56.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.add_space(18.0);
                    let (_, value) = progress_bar(ui, progress, &p, 8.0);
                    if let Some(value) = value {
                        self.player
                            .seek_ms((value * track.duration_ms as f32) as i64);
                    }
                    ui.add_space(3.0);
                    let galley = ui.painter().layout_no_wrap(
                        format!(
                            "{} / {}",
                            format_duration(self.player.position_ms()),
                            format_duration(track.duration_ms)
                        ),
                        FontId::new(10.0, display.clone()),
                        p.dim,
                    );
                    ui.painter().galley(ui.cursor().min, galley, p.dim);
                },
            );
            ui.add_space(12.0);
            if width > 1000.0 {
                if icon_button(
                    ui,
                    if self.player.volume <= 0.01 {
                        Icon::Mute
                    } else {
                        Icon::Volume
                    },
                    30.0,
                    &p,
                    p.gray,
                    None,
                    false,
                )
                .clicked()
                {
                    if self.player.volume <= 0.01 {
                        self.player.set_volume(self.prefs.volume.max(0.5));
                    } else {
                        self.prefs.volume = self.player.volume;
                        self.player.set_volume(0.0);
                    }
                }
                let (_, value) = volume_bar(ui, self.player.volume, &p, 80.0);
                if let Some(value) = value {
                    self.player.set_volume(value);
                    self.prefs.volume = value;
                }
            }
            if icon_button(ui, Icon::Text, 32.0, &p, p.gray, None, false).clicked() {
                self.open_lyrics(track.id);
            }
            // Пиктограмма ноты — окно эквалайзера (ЗВУК).
            if icon_button(ui, Icon::Note, 32.0, &p, p.gray, None, self.show_sound).clicked() {
                self.show_sound = true;
            }
            let center_end = ui.cursor().left();
            self.mini_center_width = (center_end - center_begin).max(1.0);
        });
        let _ = row;
    }

    fn library_screen(&mut self, ui: &mut Ui) {
        if let Some(id) = self.open_playlist {
            self.playlist_detail_screen(ui, id);
            return;
        }
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut actions = Vec::new();

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(title_text(lang, "БИБЛИОТЕКА"))
                        .font(FontId::new(28.0, display.clone()))
                        .color(p.text),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                search_field_with_clear(ui, &mut self.search, &tr(lang, "ПОИСК"), &p, 220.0);
            });
        });
        ui.add_space(14.0);

        if self.search.is_empty() {
            ui.horizontal(|ui| {
                section_title(ui, &tr(lang, "ПЛЕЙЛИСТЫ"), &p);
            });
            ui.add_space(6.0);
            if self.playlists.is_empty() {
                // Пусто: иконка по центру вместо текста-заглушки.
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0);
                    if add_playlist_icon(ui, 46.0, &p).clicked() {
                        actions.push(Action::NewPlaylist);
                    }
                    ui.add_space(10.0);
                });
            } else {
                let playlists = self.playlists.clone();
                ScrollArea::horizontal()
                    .id_salt("playlists_row")
                    .max_height(160.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for playlist in &playlists {
                                if let Some(action) = playlist_card(
                                    ui,
                                    playlist,
                                    &self.textures,
                                    &p,
                                    &body,
                                    &display,
                                    lang,
                                ) {
                                    actions.push(action);
                                }
                            }
                            // Создание нового плейлиста — сразу за последней карточкой.
                            ui.add_space(2.0);
                            if add_playlist_icon(ui, 46.0, &p).clicked() {
                                actions.push(Action::NewPlaylist);
                            }
                        });
                    });
            }
            ui.add_space(14.0);
        }

        ui.horizontal(|ui| {
            section_title(ui, &tr(lang, "ВСЕ ТРЕКИ"), &p);
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("{}", self.tracks.len()))
                    .size(11.0)
                    .color(p.dim)
                    .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let select_label = if self.selection_mode {
                    tr(lang, "ОТМЕНА").to_string()
                } else {
                    tr(lang, "ВЫБРАТЬ").to_string()
                };
                if equal_width_button(ui, &select_label, 8.0, &p).clicked() {
                    if self.selection_mode {
                        actions.push(Action::ClearSelection);
                    } else {
                        self.selection_mode = true;
                    }
                }
                self.sort_menu_sized(ui, &p, &body, SortScope::Library, 8.0);
            });
        });
        ui.add_space(4.0);
        if self.selection_mode {
            let ids = self.visible_library_ids();
            self.selection_bar(
                ui,
                SelectionKind::Library,
                &p,
                &body,
                &mut actions,
                Some(Action::SelectAll(ids)),
            );
            ui.add_space(4.0);
        }

        let ids = self.visible_library_ids();
        if self.tracks.is_empty() {
            let action = empty_state(
                ui,
                &p,
                &body,
                &display,
                lang,
                "БИБЛИОТЕКА ПУСТА",
                "ДОБАВЬТЕ ПАПКУ С МУЗЫКОЙ",
                Some((&tr(lang, "ВЫБРАТЬ ПАПКУ"), Action::ChooseFolder)),
            );
            if let Some(action) = action {
                actions.push(action);
            }
        } else if ids.is_empty() {
            let action = empty_state(
                ui,
                &p,
                &body,
                &display,
                lang,
                "НИЧЕГО НЕ НАЙДЕНО",
                "ПОИСК",
                Some((&tr(lang, "СБРОСИТЬ"), Action::ClearPickerSearch)),
            );
            if let Some(action) = action {
                actions.push(action);
            }
        } else {
            let style = RowStyle {
                palette: p,
                lang,
                playing_id: self.now_playing,
                selection_mode: self.selection_mode,
                show_album: true,
                font_body: body.clone(),
                font_display: display.clone(),
            };
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (index, id) in ids.iter().enumerate() {
                        let Some(track) = self.track_by_id(*id).cloned() else {
                            continue;
                        };
                        let selected = self.selected.contains(id);
                        draw_track_row(
                            ui,
                            &track,
                            index,
                            &ids,
                            &self.textures,
                            &style,
                            selected,
                            &mut actions,
                        );
                    }
                    ui.add_space(12.0);
                });
        }

        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    fn sort_menu_sized(
        &mut self,
        ui: &mut Ui,
        palette: &Palette,
        family: &FontFamily,
        scope: SortScope,
        size: f32,
    ) {
        let _ = family;
        let lang = self.lang;
        let unsorted = matches!(scope, SortScope::Playlist);
        // Кнопка того же размера, что и «ВЫБРАТЬ»: меню открывается поверх неё.
        let button = crate::widgets::equal_width_button(ui, &tr(lang, "СОРТИРОВКА"), size, palette);
        let popup_id = ui.make_persistent_id(("sort_popup", scope as u8));
        if button.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(popup_id));
        }
        if !ui.memory(|mem| mem.is_popup_open(popup_id)) {
            return;
        }
        let mut close = false;
        egui::Area::new(popup_id)
            .order(egui::Order::Foreground)
            .fixed_pos(button.rect.left_bottom() + Vec2::new(0.0, 4.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(190.0);
                    let current = match scope {
                        SortScope::Library => self.sort_library.by,
                        SortScope::Favorites => self.sort_favorites.by,
                        SortScope::Playlist => self.sort_playlist.by,
                    };
                    let mut criteria = vec![
                        TrackSort::Title,
                        TrackSort::Added,
                        TrackSort::Modified,
                        TrackSort::TrackNo,
                    ];
                    criteria.push(TrackSort::Playlist);
                    for criterion in criteria {
                        if unsorted && criterion == TrackSort::Playlist {
                            continue;
                        }
                        if ui
                            .selectable_label(
                                current == criterion,
                                RichText::new(tr(lang, criterion.label())).size(12.0),
                            )
                            .clicked()
                        {
                            match scope {
                                SortScope::Library => {
                                    self.sort_library.by = criterion;
                                    self.prefs.sort_library = Some(self.sort_library.encode());
                                }
                                SortScope::Favorites => {
                                    self.sort_favorites.by = criterion;
                                    self.prefs.sort_favorites = Some(self.sort_favorites.encode());
                                }
                                SortScope::Playlist => {
                                    self.sort_playlist.by = criterion;
                                    self.prefs.sort_playlist = Some(self.sort_playlist.encode());
                                }
                            }
                            close = true;
                        }
                    }
                });
            });
        if close || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.memory_mut(|mem| mem.close_popup());
        }
    }

    fn sort_menu(&mut self, ui: &mut Ui, palette: &Palette, family: &FontFamily, scope: SortScope) {
        self.sort_menu_sized(ui, palette, family, scope, 9.0);
    }

    fn selection_bar(
        &mut self,
        ui: &mut Ui,
        kind: SelectionKind,
        palette: &Palette,
        family: &FontFamily,
        actions: &mut Vec<Action>,
        select_all: Option<Action>,
    ) {
        let lang = self.lang;
        egui::Frame::none()
            .fill(palette.surface_high)
            .inner_margin(Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}: {}", tr(lang, "ВЫБРАНО"), self.selected.len()))
                            .size(10.0)
                            .color(palette.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let label = match kind {
                            SelectionKind::Library | SelectionKind::Album => "УДАЛИТЬ",
                            SelectionKind::Favorites => "УБРАТЬ ИЗ ИЗБРАННОГО",
                            SelectionKind::Playlist(_) => "УБРАТЬ ИЗ ПЛЕЙЛИСТА",
                        };
                        if glyph_button(
                            ui,
                            &tr(lang, label),
                            9.0,
                            palette,
                            true,
                            !self.selected.is_empty(),
                        )
                        .clicked()
                        {
                            let ids: Vec<i64> = self.selected.iter().copied().collect();
                            match kind {
                                SelectionKind::Library | SelectionKind::Album => {
                                    actions.push(Action::DeleteTracks(ids));
                                }
                                SelectionKind::Favorites => {
                                    actions.push(Action::RemoveFavorites(ids));
                                }
                                SelectionKind::Playlist(id) => {
                                    actions.push(Action::RemoveFromPlaylistMany(id, ids));
                                }
                            }
                        }
                        if glyph_button(ui, &tr(lang, "СНЯТЬ ВЫДЕЛЕНИЕ"), 9.0, palette, false, true)
                            .clicked()
                        {
                            actions.push(Action::ClearSelection);
                        }
                        if let Some(action) = select_all {
                            if glyph_button(ui, &tr(lang, "ВЫБРАТЬ ВСЕ"), 9.0, palette, false, true)
                                .clicked()
                            {
                                actions.push(action);
                            }
                        }
                        let _ = family;
                    });
                });
            });
    }

    fn albums_screen(&mut self, ui: &mut Ui) {
        if let Some(key) = self.open_album.clone() {
            self.album_detail_screen(ui, &key);
            return;
        }
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut actions = Vec::new();
        let albums_all = self.albums();
        let album_query = SearchQuery::new(&self.album_search);
        let albums: Vec<Album> = albums_all
            .into_iter()
            .filter(|album| {
                album_query.is_empty()
                    || album_query.matches_text(&album.name)
                    || album_query.matches_text(&album.artist)
            })
            .collect();

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(title_text(lang, "АЛЬБОМЫ"))
                        .font(FontId::new(28.0, display.clone()))
                        .color(p.text),
                );
                ui.label(
                    RichText::new(format!("{}: {}", tr(lang, "АЛЬБОМОВ"), albums.len()))
                        .size(10.0)
                        .color(p.dim),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                // Поиск сверху, «ВЫБРАТЬ» — под ним.
                ui.vertical(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        search_field_with_clear(
                            ui,
                            &mut self.album_search,
                            &tr(lang, "ПОИСК"),
                            &p,
                            220.0,
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let select_label = if self.album_selection {
                            tr(lang, "ОТМЕНА").to_string()
                        } else {
                            tr(lang, "ВЫБРАТЬ").to_string()
                        };
                        if glyph_button(ui, &select_label, 9.0, &p, false, true).clicked() {
                            if self.album_selection {
                                actions.push(Action::ClearAlbumSelection);
                            } else {
                                self.album_selection = true;
                                self.selected_albums.clear();
                            }
                        }
                    });
                });
            });
        });
        ui.add_space(18.0);

        if self.album_selection {
            let keys: Vec<String> = albums.iter().map(|a| a.key.clone()).collect();
            egui::Frame::none()
                .fill(p.surface_high)
                .inner_margin(Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                tr(lang, "ВЫБРАНО"),
                                self.selected_albums.len()
                            ))
                            .size(10.0)
                            .color(p.text),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if glyph_button(
                                ui,
                                &tr(lang, "УДАЛИТЬ"),
                                9.0,
                                &p,
                                true,
                                !self.selected_albums.is_empty(),
                            )
                            .clicked()
                            {
                                let keys: Vec<String> =
                                    self.selected_albums.iter().cloned().collect();
                                actions.push(Action::DeleteAlbums(keys));
                            }
                            if glyph_button(ui, &tr(lang, "СНЯТЬ ВЫДЕЛЕНИЕ"), 9.0, &p, false, true)
                                .clicked()
                            {
                                actions.push(Action::ClearAlbumSelection);
                            }
                            if glyph_button(ui, &tr(lang, "ВЫБРАТЬ ВСЕ"), 9.0, &p, false, true)
                                .clicked()
                            {
                                actions.push(Action::SelectAllAlbums(keys));
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }

        if albums.is_empty() {
            empty_state(
                ui,
                &p,
                &body,
                &display,
                lang,
                "АЛЬБОМОВ ПОКА НЕТ",
                "ДОБАВЬТЕ ПАПКУ С МУЗЫКОЙ",
                None,
            );
        } else {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for album in &albums {
                            let selected = self.selected_albums.contains(&album.key);
                            let response = album_card(
                                ui,
                                album,
                                &self.textures,
                                &p,
                                &body,
                                &display,
                                lang,
                                self.album_selection,
                                selected,
                            );
                            if response.clicked() {
                                if self.album_selection {
                                    actions.push(Action::ToggleAlbumSelect(album.key.clone()));
                                } else {
                                    actions.push(Action::OpenAlbum(album.key.clone()));
                                }
                            }
                            let key = album.key.clone();
                            response.context_menu(|ui| {
                                if ui.button(tr(lang, "УДАЛИТЬ АЛЬБОМ").to_string()).clicked()
                                {
                                    actions.push(Action::DeleteAlbum(key.clone()));
                                    ui.close_menu();
                                }
                            });
                        }
                    });
                    ui.add_space(20.0);
                });
        }

        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    fn album_detail_screen(&mut self, ui: &mut Ui, key: &str) {
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut actions = Vec::new();
        let albums = self.albums();
        let Some(album) = albums.into_iter().find(|a| a.key == key) else {
            ui.label(RichText::new(tr(lang, "АЛЬБОМ ПУСТ")).color(p.dim));
            if glyph_button(ui, &tr(lang, "НАЗАД"), 10.0, &p, false, true).clicked() {
                self.open_album = None;
            }
            return;
        };
        ui.horizontal(|ui| {
            if icon_button(ui, Icon::Back, 32.0, &p, p.text, None, false).clicked() {
                actions.push(Action::Back);
            }
            section_title(ui, &tr(lang, "АЛЬБОМ"), &p);
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(150.0), Sense::hover());
            draw_cover(
                ui.painter(),
                rect,
                album
                    .artwork
                    .as_deref()
                    .and_then(|path| self.textures.get(path)),
                &p,
                album.key.len() as u64,
            );
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(album.name.clone())
                        .font(FontId::new(30.0, display.clone()))
                        .color(p.text),
                );
                ui.label(
                    RichText::new(if album.artist.is_empty() {
                        tr(lang, "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ").to_string()
                    } else {
                        album.artist.clone()
                    })
                    .size(12.0)
                    .color(p.gray),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{}: {} · {}",
                        tr(lang, "ТРЕКОВ"),
                        album.track_count,
                        format_total(album.duration_ms)
                    ))
                    .size(10.0)
                    .color(p.dim),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let ids = self.visible_album_ids(key);
                    if glyph_button(
                        ui,
                        &tr(lang, "СЛУШАТЬ ВСЁ"),
                        10.0,
                        &p,
                        true,
                        !ids.is_empty(),
                    )
                    .clicked()
                    {
                        actions.push(Action::PlayAll(ids));
                    }
                    if glyph_button(ui, &tr(lang, "ВЫБРАТЬ"), 9.0, &p, false, true).clicked()
                    {
                        self.selection_mode = !self.selection_mode;
                        self.selected.clear();
                    }
                    if glyph_button(ui, &tr(lang, "УДАЛИТЬ АЛЬБОМ"), 9.0, &p, false, true).clicked()
                    {
                        actions.push(Action::DeleteAlbum(key.to_string()));
                    }
                });
            });
        });
        ui.add_space(12.0);

        if self.selection_mode {
            let ids = self.visible_album_ids(key);
            self.selection_bar(
                ui,
                SelectionKind::Album,
                &p,
                &body,
                &mut actions,
                Some(Action::SelectAll(ids)),
            );
            ui.add_space(6.0);
        }
        let ids = self.visible_album_ids(key);
        if ids.is_empty() {
            ui.label(
                RichText::new(tr(lang, "АЛЬБОМ ПУСТ"))
                    .size(12.0)
                    .color(p.dim),
            );
        } else {
            let style = RowStyle {
                palette: p,
                lang,
                playing_id: self.now_playing,
                selection_mode: self.selection_mode,
                show_album: false,
                font_body: body.clone(),
                font_display: display.clone(),
            };
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (index, id) in ids.iter().enumerate() {
                        let Some(track) = self.track_by_id(*id).cloned() else {
                            continue;
                        };
                        let selected = self.selected.contains(id);
                        draw_track_row(
                            ui,
                            &track,
                            index,
                            &ids,
                            &self.textures,
                            &style,
                            selected,
                            &mut actions,
                        );
                    }
                });
        }
        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    fn online_screen(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut actions = Vec::new();

        ui.label(
            RichText::new(title_text(lang, "ПОИСК"))
                .font(FontId::new(28.0, display.clone()))
                .color(p.text),
        );
        ui.label(
            RichText::new(tr(lang, "ОНЛАЙН-ТРЕКИ · ЗВУК ИЗ ИНТЕРНЕТА"))
                .size(10.0)
                .color(p.dim),
        );
        ui.add_space(12.0);
        let before = self.online_query.clone();
        let field = search_field(
            ui,
            &mut self.online_query,
            &tr(lang, "Поиск треков и исполнителей"),
            &p,
            460.0,
        );
        if field.changed() || self.online_query != before {
            self.online_debounce = Some(std::time::Instant::now());
            if self.online_query.trim().chars().count() < 2 {
                self.online_debounce = None;
                self.online_results.clear();
                self.online_status = OnlineStatus::Idle;
                self.online_message.clear();
            }
        }
        ui.add_space(8.0);
        divider(ui, &p);
        ui.add_space(8.0);

        let status = self.online_status;
        if status == OnlineStatus::Loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    RichText::new(tr(lang, "ЗАГРУЗКА"))
                        .size(10.0)
                        .color(p.accent),
                );
            });
            ui.add_space(8.0);
        }

        if status == OnlineStatus::Failed {
            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(title_text(lang, "КАТАЛОГ НЕ ОТВЕЧАЕТ"))
                        .font(FontId::new(17.0, display.clone()))
                        .color(p.gray),
                );
                let message = if self.online_message.is_empty() {
                    tr(lang, "Проверьте интернет и попробуйте снова.").to_string()
                } else {
                    tr(
                        lang,
                        "Каталог не отвечает. Проверьте интернет и попробуйте снова.",
                    )
                    .to_string()
                };
                ui.label(RichText::new(message).size(11.0).color(p.dim));
                ui.add_space(12.0);
                if glyph_button(ui, &tr(lang, "ПОВТОРИТЬ"), 10.0, &p, true, true).clicked()
                {
                    actions.push(Action::OnlineSearch);
                }
            });
        } else if status == OnlineStatus::Empty {
            let action = empty_state(
                ui,
                &p,
                &body,
                &display,
                lang,
                "Ничего не найдено",
                "Попробуйте другое название, исполнителя или альбом.",
                None,
            );
            if let Some(action) = action {
                actions.push(action);
            }
        } else if status == OnlineStatus::Ready {
            let results = self.online_results.clone();
            let saved: Vec<(bool, Option<i64>)> = results
                .iter()
                .map(|track| match self.saved_online(&track.id) {
                    Some(row) => (row.favorite, Some(row.id)),
                    None => (false, None),
                })
                .collect();
            section_title(
                ui,
                &format!("{} · {}", tr(lang, "РЕЗУЛЬТАТЫ"), results.len()),
                &p,
            );
            ui.add_space(4.0);
            ScrollArea::vertical()
                .id_salt("online_results")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (index, track) in results.iter().enumerate() {
                        let (favorite, row_id) = saved[index];
                        draw_online_row(
                            ui,
                            track,
                            favorite,
                            row_id.is_some() && self.now_playing == row_id,
                            index,
                            &self.textures,
                            &p,
                            &body,
                            &display,
                            &mut actions,
                        );
                    }
                });
        } else {
            let history = self.online_history_tracks();
            if history.is_empty() {
                let action = empty_state(
                    ui,
                    &p,
                    &body,
                    &display,
                    lang,
                    "Поиск музыки",
                    "Найдите трек по названию или исполнителю. Прослушанные онлайн-треки появятся в истории.",
                    None,
                );
                if let Some(action) = action {
                    actions.push(action);
                }
            } else {
                section_title(
                    ui,
                    &format!("{} · {}", tr(lang, "ИСТОРИЯ"), history.len()),
                    &p,
                );
                ui.add_space(4.0);
                let ids: Vec<i64> = history.iter().map(|t| t.id).collect();
                let style = RowStyle {
                    palette: p,
                    lang,
                    playing_id: self.now_playing,
                    selection_mode: false,
                    show_album: true,
                    font_body: body.clone(),
                    font_display: display.clone(),
                };
                ScrollArea::vertical()
                    .id_salt("online_history")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (index, track) in history.iter().enumerate() {
                            draw_track_row(
                                ui,
                                track,
                                index,
                                &ids,
                                &self.textures,
                                &style,
                                false,
                                &mut actions,
                            );
                        }
                    });
            }
        }

        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    fn favorites_screen(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut actions = Vec::new();
        let ids = self.visible_favorite_ids();
        let favorites: Vec<Track> = ids
            .iter()
            .filter_map(|id| self.track_by_id(*id).cloned())
            .collect();
        let total: i64 = favorites.iter().map(|t| t.duration_ms).sum();

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(title_text(lang, "ИЗБРАННОЕ"))
                        .font(FontId::new(28.0, display.clone()))
                        .color(p.text),
                );
                ui.label(
                    RichText::new(format!(
                        "{}: {} · {}",
                        tr(lang, "ТРЕКОВ"),
                        favorites.len(),
                        format_total(total)
                    ))
                    .size(10.0)
                    .color(p.dim),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                // Поиск сверху, сортировка — под ним.
                ui.vertical(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        search_field_with_clear(
                            ui,
                            &mut self.fav_search,
                            &tr(lang, "ПОИСК"),
                            &p,
                            220.0,
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.sort_menu(ui, &p, &body, SortScope::Favorites);
                    });
                });
            });
        });
        ui.add_space(14.0);
        if self.selection_mode {
            let ids = self.visible_favorite_ids();
            self.selection_bar(
                ui,
                SelectionKind::Favorites,
                &p,
                &body,
                &mut actions,
                Some(Action::SelectAll(ids)),
            );
            ui.add_space(6.0);
        }
        if favorites.is_empty() {
            let action = empty_state(
                ui,
                &p,
                &body,
                &display,
                lang,
                "НИЧЕГО НЕ НАЙДЕНО",
                "В ИЗБРАННОЕ",
                None,
            );
            if let Some(action) = action {
                actions.push(action);
            }
        } else {
            let ids: Vec<i64> = favorites.iter().map(|t| t.id).collect();
            let style = RowStyle {
                palette: p,
                lang,
                playing_id: self.now_playing,
                selection_mode: self.selection_mode,
                show_album: true,
                font_body: body.clone(),
                font_display: display.clone(),
            };
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (index, track) in favorites.iter().enumerate() {
                        let selected = self.selected.contains(&track.id);
                        draw_track_row(
                            ui,
                            track,
                            index,
                            &ids,
                            &self.textures,
                            &style,
                            selected,
                            &mut actions,
                        );
                    }
                });
        }

        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    fn playlist_detail_screen(&mut self, ui: &mut Ui, playlist_id: i64) {
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut actions = Vec::new();
        let Some(playlist) = self.playlist(playlist_id).cloned() else {
            self.open_playlist = None;
            return;
        };
        let ids = self.visible_playlist_ids();
        let total: i64 = ids
            .iter()
            .filter_map(|id| self.track_by_id(*id))
            .map(|t| t.duration_ms)
            .sum();
        // Только собственная обложка плейлиста: подставлять обложку первого
        // трека нельзя — иначе плейлист без обложки выглядит так, будто она у него есть.
        let cover = playlist
            .cover
            .clone()
            .and_then(|path| self.textures.get(&path).cloned());

        ui.horizontal(|ui| {
            if icon_button(ui, Icon::Back, 32.0, &p, p.text, None, false).clicked() {
                actions.push(Action::Back);
            }
            section_title(ui, &tr(lang, "ПЛЕЙЛИСТ"), &p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_button(ui, Icon::Trash, 30.0, &p, p.gray, None, false).clicked() {
                    actions.push(Action::DeletePlaylist(playlist_id));
                }
                if icon_button(ui, Icon::Edit, 30.0, &p, p.gray, None, false).clicked() {
                    actions.push(Action::EditPlaylist(playlist_id));
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(140.0), Sense::hover());
            draw_cover(ui.painter(), rect, cover.as_ref(), &p, playlist_id as u64);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(playlist.name.clone())
                        .font(FontId::new(30.0, display.clone()))
                        .color(p.text),
                );
                if !playlist.description.is_empty() {
                    ui.label(
                        RichText::new(playlist.description.clone())
                            .size(11.0)
                            .color(p.gray),
                    );
                }
                ui.label(
                    RichText::new(format!(
                        "{}: {} · {}",
                        tr(lang, "ТРЕКОВ"),
                        ids.len(),
                        format_total(total)
                    ))
                    .size(10.0)
                    .color(p.dim),
                );
            });
        });
        ui.add_space(12.0);
        // Фиксированная высота строки: поиск, SELECT и SORT выравниваются по центру.
        let row_h = 30.0;
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), row_h),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(240.0, row_h),
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        search_field(ui, &mut self.search, &tr(lang, "ПОИСК"), &p, 240.0);
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(96.0, row_h),
                        Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            self.sort_menu(ui, &p, &body, SortScope::Playlist);
                        },
                    );
                    let select_label = if self.selection_mode {
                        tr(lang, "ОТМЕНА").to_string()
                    } else {
                        tr(lang, "ВЫБРАТЬ").to_string()
                    };
                    ui.allocate_ui_with_layout(
                        Vec2::new(104.0, row_h),
                        Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            if glyph_button(ui, &select_label, 9.0, &p, false, true).clicked() {
                                if self.selection_mode {
                                    actions.push(Action::ClearSelection);
                                } else {
                                    self.selection_mode = true;
                                    self.selected.clear();
                                }
                            }
                        },
                    );
                    if self.selection_mode {
                        let ids = self.visible_playlist_ids();
                        ui.allocate_ui_with_layout(
                            Vec2::new(110.0, row_h),
                            Layout::centered_and_justified(egui::Direction::LeftToRight),
                            |ui| {
                                if glyph_button(ui, &tr(lang, "ВЫБРАТЬ ВСЕ"), 9.0, &p, false, true)
                                    .clicked()
                                {
                                    actions.push(Action::SelectAll(ids));
                                }
                            },
                        );
                    }
                });
            },
        );
        ui.add_space(4.0);
        if self.selection_mode {
            let ids = self.visible_playlist_ids();
            self.selection_bar(
                ui,
                SelectionKind::Playlist(playlist_id),
                &p,
                &body,
                &mut actions,
                Some(Action::SelectAll(ids)),
            );
            ui.add_space(4.0);
        }
        if ids.is_empty() {
            let action = empty_state(
                ui,
                &p,
                &body,
                &display,
                lang,
                "ПЛЕЙЛИСТ ПУСТ",
                "ДОБАВЬТЕ ТРЕКИ ИЗ МЕНЮ ТРЕКА",
                Some((
                    &tr(lang, "ДОБАВИТЬ ТРЕКИ"),
                    Action::AddTracksToPlaylist(playlist_id),
                )),
            );
            if let Some(action) = action {
                actions.push(action);
            }
        } else {
            let style = RowStyle {
                palette: p,
                lang,
                playing_id: self.now_playing,
                selection_mode: self.selection_mode,
                show_album: true,
                font_body: body.clone(),
                font_display: display.clone(),
            };
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (index, id) in ids.iter().enumerate() {
                        let Some(track) = self.track_by_id(*id).cloned() else {
                            continue;
                        };
                        let selected = self.selected.contains(id);
                        draw_track_row(
                            ui,
                            &track,
                            index,
                            &ids,
                            &self.textures,
                            &style,
                            selected,
                            &mut actions,
                        );
                    }
                });
        }
        let ctx = ui.ctx().clone();
        for action in actions {
            self.apply_action(&ctx, action);
        }
    }

    pub(crate) fn onboarding(&mut self, ctx: &egui::Context) {
        let p = self.pal();
        let lang = self.lang;
        let _display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let brand = self.fam(FontPurpose::Brand);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(p.background).inner_margin(Margin::same(28.0)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();
                let step = 26.0;
                let mut y = rect.top();
                while y < rect.bottom() {
                    let mut x = rect.left();
                    while x < rect.right() {
                        if ((x as i32 / 26) * 7 + (y as i32 / 26) * 13) % 11 == 0 {
                            painter.rect_filled(
                                Rect::from_min_size(Pos2::new(x, y), Vec2::splat(2.0)),
                                0.0,
                                p.surface_high,
                            );
                        }
                        x += step;
                    }
                    y += step;
                }
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() * 0.16).max(10.0));
                    ui.label(
                        RichText::new(spaced("PIXTONE"))
                            .font(FontId::new(64.0, brand))
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(spaced(&tr(lang, "ЛИЧНЫЙ ПЛЕЕР").to_uppercase()))
                            .size(10.0)
                            .color(p.accent),
                    );
                    ui.add_space(26.0);
                    ui.label(
                        RichText::new(tr(lang, "PIXTONE — плеер, который вы запустите снова. Он умеет читать вашу папку с MP3 и хранить музыку только на этом устройстве."))
                            .size(13.0)
                            .color(p.gray),
                    );
                    ui.add_space(24.0);
                    if glyph_button(ui, &tr(lang, "ВЫБРАТЬ ПАПКУ"), 13.0, &p, true, true).clicked()
                    {
                        self.choose_folder();
                    }
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(tr(lang, "Выберите папку с аудиофайлами"))
                            .size(10.0)
                            .color(p.dim),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr(lang, "Можно перетащить папку прямо в окно"))
                            .size(10.0)
                            .color(p.dim),
                    );
                });
            });
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            let folder = if path.is_dir() {
                path
            } else {
                path.parent().map(PathBuf::from).unwrap_or(path)
            };
            self.prefs.folder_uri = Some(folder.to_string_lossy().to_string());
            self.prefs.folder_name = Some(
                folder
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| folder.to_string_lossy().to_string()),
            );
            self.prefs.onboarding_done = true;
            self.save_prefs();
            self.start_scan();
        }
        let _ = body;
    }

    pub(crate) fn compact_ui(&mut self, ctx: &egui::Context) {
        let p = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.background)
                    .inner_margin(Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                if let Some(track) = self.current_track().cloned() {
                    let size = (ui.available_width().min(ui.available_height() - 150.0))
                        .clamp(110.0, 260.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(4.0);
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                        draw_cover(
                            ui.painter(),
                            rect,
                            track
                                .artwork
                                .as_deref()
                                .and_then(|path| self.textures.get(path)),
                            &p,
                            seed_for(&track),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(track.effective_title())
                                .font(FontId::new(14.0, body.clone()))
                                .color(p.text),
                        );
                        let artist = track.effective_artist();
                        ui.label(
                            RichText::new(if artist.is_empty() {
                                tr(lang, "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ").to_string()
                            } else {
                                artist
                            })
                            .size(10.0)
                            .color(p.gray),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let gap = ((ui.available_width() - 150.0) * 0.5).max(0.0);
                            ui.add_space(gap);
                            if icon_button(ui, Icon::Previous, 38.0, &p, p.text, None, false)
                                .clicked()
                            {
                                self.previous_track();
                            }
                            if icon_button(
                                ui,
                                if self.player.is_playing() {
                                    Icon::Pause
                                } else {
                                    Icon::Play
                                },
                                48.0,
                                &p,
                                p.background,
                                Some(p.accent),
                                false,
                            )
                            .clicked()
                            {
                                self.toggle_play();
                            }
                            if icon_button(ui, Icon::Next, 38.0, &p, p.text, None, false).clicked()
                            {
                                self.advance_track(false);
                            }
                        });
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.add_space(ui.available_height() * 0.32);
                        ui.label(
                            RichText::new(spaced("PIXTONE"))
                                .font(FontId::new(30.0, display.clone()))
                                .color(p.text),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr(lang, "НИЧЕГО НЕ ИГРАЕТ"))
                                .size(10.0)
                                .color(p.dim),
                        );
                        ui.add_space(16.0);
                        if glyph_button(ui, &tr(lang, "РАЗВЕРНУТЬ"), 10.0, &p, false, true)
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(
                                1280.0, 800.0,
                            )));
                        }
                    });
                }
            });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SortScope {
    Library,
    Favorites,
    Playlist,
}

#[derive(Clone, Copy)]
pub(crate) enum SelectionKind {
    Library,
    Album,
    Favorites,
    Playlist(i64),
}

fn playlist_card(
    ui: &mut Ui,
    playlist: &Playlist,
    textures: &std::collections::HashMap<String, TextureHandle>,
    palette: &Palette,
    body: &FontFamily,
    display: &FontFamily,
    lang: Lang,
) -> Option<Action> {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(142.0, 150.0), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 1.0, palette.surface);
    }
    let cover_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.top() + 8.0),
        Vec2::splat(122.0),
    );
    draw_cover(
        ui.painter(),
        cover_rect,
        playlist
            .cover
            .as_deref()
            .and_then(|path| textures.get(path)),
        palette,
        playlist.id as u64,
    );
    text_clipped(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(cover_rect.left(), cover_rect.bottom() + 5.0),
            Pos2::new(cover_rect.right(), cover_rect.bottom() + 20.0),
        ),
        &playlist.name,
        FontId::new(12.0, body.clone()),
        palette.text,
    );
    text_clipped(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(cover_rect.left(), cover_rect.bottom() + 21.0),
            Pos2::new(cover_rect.right(), cover_rect.bottom() + 34.0),
        ),
        &format!("{}: {}", tr(lang, "ТРЕКОВ"), playlist.track_count),
        FontId::new(9.0, display.clone()),
        palette.dim,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let mut action = None;
    if response.clicked() {
        action = Some(Action::OpenPlaylist(playlist.id));
    }
    response.context_menu(|ui| {
        if ui
            .button(tr(lang, "УДАЛИТЬ ПЛЕЙЛИСТ").to_string())
            .clicked()
        {
            action = Some(Action::DeletePlaylist(playlist.id));
            ui.close_menu();
        }
    });
    action
}

fn album_card(
    ui: &mut Ui,
    album: &Album,
    textures: &std::collections::HashMap<String, TextureHandle>,
    palette: &Palette,
    body: &FontFamily,
    display: &FontFamily,
    lang: Lang,
    selection_mode: bool,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(168.0, 212.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 1.0, palette.surface_high);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 1.0, palette.surface);
    }
    let cover_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, rect.top() + 8.0),
        Vec2::splat(152.0),
    );
    draw_cover(
        ui.painter(),
        cover_rect,
        album.artwork.as_deref().and_then(|path| textures.get(path)),
        palette,
        album.key.len() as u64,
    );
    if selection_mode {
        let check = Rect::from_min_size(
            Pos2::new(cover_rect.left() + 8.0, cover_rect.top() + 8.0),
            Vec2::splat(22.0),
        );
        ui.painter().rect_filled(check, 3.0, palette.background);
        ui.painter().rect_stroke(
            check,
            3.0,
            Stroke::new(
                1.0_f32,
                if selected {
                    palette.accent
                } else {
                    palette.dim
                },
            ),
        );
        if selected {
            icon_painter(ui.painter(), check.shrink(3.0), Icon::Check, palette.accent);
        }
        if selected {
            ui.painter()
                .rect_stroke(rect, 1.0, Stroke::new(1.5_f32, palette.accent));
        }
    }
    text_clipped(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(cover_rect.left(), cover_rect.bottom() + 6.0),
            Pos2::new(cover_rect.right(), cover_rect.bottom() + 22.0),
        ),
        &album.name,
        FontId::new(12.0, body.clone()),
        palette.text,
    );
    text_clipped(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(cover_rect.left(), cover_rect.bottom() + 22.0),
            Pos2::new(cover_rect.right(), cover_rect.bottom() + 36.0),
        ),
        &album.artist,
        FontId::new(10.0, body.clone()),
        palette.gray,
    );
    text_clipped(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(cover_rect.left(), cover_rect.bottom() + 36.0),
            Pos2::new(cover_rect.right(), cover_rect.bottom() + 48.0),
        ),
        &format!("{}: {}", tr(lang, "ТРЕКОВ"), album.track_count),
        FontId::new(9.0, display.clone()),
        palette.dim,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn draw_online_row(
    ui: &mut Ui,
    track: &OnlineTrack,
    favorite: bool,
    is_current: bool,
    index: usize,
    textures: &std::collections::HashMap<String, TextureHandle>,
    p: &Palette,
    body: &FontFamily,
    display: &FontFamily,
    actions: &mut Vec<Action>,
) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 1.0, p.surface);
    }
    if is_current {
        let bar = Rect::from_min_size(rect.left_top(), Vec2::new(2.0, rect.height()));
        ui.painter().rect_filled(bar, 0.0, p.accent);
    }
    let cover_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 4.0, rect.top() + 8.0),
        Vec2::splat(38.0),
    );
    let texture = track.cover_url.as_deref().and_then(|url| textures.get(url));
    let seed = (index as u64) ^ (track.title.len() as u64) ^ (track.id.len() as u64);
    draw_cover(ui.painter(), cover_rect, texture, p, seed);

    let heart_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 92.0, rect.center().y),
        Vec2::splat(30.0),
    );
    let queue_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 58.0, rect.center().y),
        Vec2::splat(30.0),
    );
    let list_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 24.0, rect.center().y),
        Vec2::splat(30.0),
    );
    let duration_rect = Rect::from_min_max(
        Pos2::new(rect.right() - 168.0, rect.top()),
        Pos2::new(rect.right() - 112.0, rect.bottom()),
    );
    let text_left = cover_rect.right() + 10.0;
    let text_width = (duration_rect.left() - text_left - 8.0).max(20.0);
    let title_rect = Rect::from_min_size(
        Pos2::new(text_left, rect.center().y - 17.0),
        Vec2::new(text_width, 18.0),
    );
    let subtitle_rect = Rect::from_min_size(
        Pos2::new(text_left, rect.center().y + 1.0),
        Vec2::new(text_width, 16.0),
    );
    text_clipped(
        ui.painter(),
        title_rect,
        &track.title,
        FontId::new(12.5, body.clone()),
        if is_current { p.accent } else { p.text },
    );
    text_clipped(
        ui.painter(),
        subtitle_rect,
        &track.subtitle(),
        FontId::new(10.0, body.clone()),
        p.gray,
    );
    text_clipped(
        ui.painter(),
        duration_rect,
        &format_duration(track.duration_ms),
        FontId::new(10.0, display.clone()),
        p.dim,
    );

    icon_painter(
        ui.painter(),
        heart_rect.shrink(8.0),
        Icon::Heart,
        if favorite { p.accent } else { p.gray },
    );
    icon_painter(ui.painter(), queue_rect.shrink(9.0), Icon::Queue, p.gray);
    icon_painter(ui.painter(), list_rect.shrink(9.0), Icon::List, p.gray);

    let base = egui::Id::new(("online_row", index, track.id.as_str()));
    let heart = ui.interact(heart_rect, base.with("heart"), Sense::click());
    let queue = ui.interact(queue_rect, base.with("queue"), Sense::click());
    let list = ui.interact(list_rect, base.with("list"), Sense::click());
    if heart.hovered() || queue.hovered() || list.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if heart.clicked() {
        actions.push(Action::OnlineFavorite(track.id.clone()));
    } else if queue.clicked() {
        actions.push(Action::OnlineQueue(track.id.clone()));
    } else if list.clicked() {
        actions.push(Action::OnlineAddToPlaylist(track.id.clone()));
    } else if response.clicked() {
        actions.push(Action::OnlinePlay(track.id.clone()));
    }
    ui.painter().hline(
        rect.x_range().shrink(46.0),
        rect.bottom(),
        Stroke::new(1.0_f32, p.line),
    );
}

fn empty_state(
    ui: &mut Ui,
    palette: &Palette,
    body: &FontFamily,
    display: &FontFamily,
    lang: Lang,
    title: &str,
    subtitle: &str,
    action: Option<(&str, Action)>,
) -> Option<Action> {
    let height = ui.available_height();
    let mut result = None;
    ui.vertical_centered(|ui| {
        ui.add_space((height * 0.18).max(20.0));
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(54.0), Sense::hover());
        icon_painter(ui.painter(), rect, Icon::Folder, palette.dim);
        ui.add_space(10.0);
        ui.label(
            RichText::new(tr(lang, title))
                .font(FontId::new(18.0, display.clone()))
                .color(palette.gray),
        );
        ui.label(
            RichText::new(tr(lang, subtitle))
                .size(11.0)
                .color(palette.dim),
        );
        let _ = body;
        if let Some((label, action)) = action {
            ui.add_space(14.0);
            if glyph_button(ui, label, 10.0, palette, true, true).clicked() {
                result = Some(action);
            }
        }
    });
    result
}
