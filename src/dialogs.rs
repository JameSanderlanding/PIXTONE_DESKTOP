use crate::app::{Action, ConfirmKind, FontPurpose, PixtonApp, PlaylistEditor, ThemeEditor};
use crate::data::*;
use crate::i18n::tr;
use crate::widgets::*;
use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Id, Margin, Order, Pos2, Rect, RichText, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};
use std::time::Instant;

/// Имя файла из названия трека/артиста: только безопасные символы.
fn sanitize_file_part(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "quote".to_string()
    } else {
        trimmed.chars().take(40).collect()
    }
}

/// Анимация ожидания: три точки по очереди «загораются» от тусклого к акцентному.
fn loading_dots(ui: &mut Ui, palette: &crate::theme::Palette) {
    const COUNT: usize = 3;
    const RADIUS: f32 = 4.0;
    const GAP: f32 = 7.0;
    let time = ui.ctx().input(|i| i.time) as f32;
    let period = 0.38_f32;
    let step = (time / period) % (COUNT as f32);
    let width = COUNT as f32 * RADIUS * 2.0 + (COUNT - 1) as f32 * GAP;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, RADIUS * 2.0), Sense::hover());
    for index in 0..COUNT {
        let distance = (step - index as f32 + COUNT as f32) % COUNT as f32;
        // 1.0 — точка «горит», 0.0 — тусклая; плавное затухание до следующего круга.
        let glow = (1.0 - distance.min(1.5) / 1.5).clamp(0.0, 1.0);
        let center = Pos2::new(
            rect.left() + RADIUS + index as f32 * (RADIUS * 2.0 + GAP),
            rect.center().y,
        );
        let dim = palette.dim;
        let accent = palette.accent;
        let color = egui::Color32::from_rgb(
            (dim.r() as f32 + (accent.r() as f32 - dim.r() as f32) * glow) as u8,
            (dim.g() as f32 + (accent.g() as f32 - dim.g() as f32) * glow) as u8,
            (dim.b() as f32 + (accent.b() as f32 - dim.b() as f32) * glow) as u8,
        );
        ui.painter().circle_filled(center, RADIUS, color);
    }
    ui.ctx().request_repaint();
}

fn menu_item(
    ui: &mut Ui,
    label: &str,
    palette: &crate::theme::Palette,
    family: &egui::FontFamily,
    accent: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.surface_high);
    }
    ui.painter().text(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(11.5, family.clone()),
        if accent { palette.accent } else { palette.text },
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn field_row(
    ui: &mut Ui,
    label: &str,
    value: &mut String,
    palette: &crate::theme::Palette,
    multiline: bool,
) {
    ui.label(
        RichText::new(spaced(&label.to_uppercase()))
            .size(9.0)
            .color(palette.dim),
    );
    let edit = egui::TextEdit::singleline(value)
        .desired_width(f32::INFINITY)
        .text_color(palette.text);
    if multiline {
        ui.add_sized(
            [ui.available_width(), 64.0],
            egui::TextEdit::multiline(value),
        );
    } else {
        ui.add(edit);
    }
}

impl PixtonApp {
    pub(crate) fn menu_popup(&mut self, ctx: &egui::Context) {
        let Some(menu) = self.menu.clone() else {
            return;
        };
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let Some(track) = self.track_by_id(menu.track_id).cloned() else {
            self.menu = None;
            return;
        };
        let screen = ctx.screen_rect();
        let pos = Pos2::new(
            menu.pos.x.min(screen.right() - 240.0).max(screen.left()),
            menu.pos.y.min(screen.bottom() - 400.0).max(screen.top()),
        );
        let mut action: Option<Action> = None;
        let area = egui::Area::new(Id::new("track_menu"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(palette.surface)
                    .stroke(Stroke::new(1.0_f32, palette.line))
                    .inner_margin(Margin::symmetric(6.0, 6.0))
                    .show(ui, |ui| {
                        ui.set_min_width(216.0);
                        ui.set_max_width(240.0);
                        let favorite_label = if track.favorite {
                            "УБРАТЬ ИЗ ИЗБРАННОГО".to_string()
                        } else {
                            "В ИЗБРАННОЕ".to_string()
                        };
                        let mut entries: Vec<(String, Action)> = vec![
                            (
                                tr(lang, &favorite_label).to_string(),
                                Action::ToggleFavorite(track.id),
                            ),
                            (
                                tr(lang, "ДОБАВИТЬ В ПЛЕЙЛИСТ").to_string(),
                                Action::AddToPlaylist(track.id),
                            ),
                            (
                                tr(lang, "ИЗМЕНИТЬ ТРЕК").to_string(),
                                Action::EditTrack(track.id),
                            ),
                        ];
                        if !track.is_online() {
                            entries.push((
                                tr(lang, "ПОДЕЛИТЬСЯ").to_string(),
                                Action::ShareTrack(track.id),
                            ));
                            entries.push((
                                tr(lang, "ОБНОВИТЬ ОБЛОЖКУ").to_string(),
                                Action::RefreshCover(track.id),
                            ));
                            entries.push((
                                tr(lang, "СМЕНИТЬ ОБЛОЖКУ").to_string(),
                                Action::ChangeCover(track.id),
                            ));
                        }
                        for (label, act) in entries {
                            if menu_item(ui, &label, &palette, &body, false).clicked() {
                                action = Some(act);
                            }
                        }
                        let (delete_label, delete_action) = if track.is_online() {
                            (
                                tr(lang, "Удалить из истории").to_string(),
                                Action::OnlineRemoveHistory(track.id),
                            )
                        } else {
                            (
                                tr(lang, "УДАЛИТЬ ИЗ БИБЛИОТЕКИ").to_string(),
                                Action::DeleteTrack(track.id),
                            )
                        };
                        if menu_item(ui, &delete_label, &palette, &body, true).clicked() {
                            action = Some(delete_action);
                        }
                    });
            });

        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let inside = pointer
            .map(|p| area.response.rect.contains(p))
            .unwrap_or(false);
        if ctx.input(|i| i.pointer.any_pressed()) && !inside {
            self.menu = None;
        }
        if let Some(action) = action {
            self.menu = None;
            self.apply_action(ctx, action);
        }
    }

    pub(crate) fn dialogs(&mut self, ctx: &egui::Context) {
        self.track_editor_window(ctx);
        self.playlist_editor_window(ctx);
        self.add_picker_window(ctx);
        self.confirm_window(ctx);
        self.theme_editor_window(ctx);
        self.lyrics_window(ctx);
        self.quote_image_window(ctx);
        self.sound_window(ctx);
        self.files_window(ctx);
        self.covers_window(ctx);
    }

    fn files_window(&mut self, ctx: &egui::Context) {
        if !self.show_files {
            return;
        }
        let palette = self.pal();
        let lang = self.lang;
        let mut open = true;
        let mut action: Option<Action> = None;
        egui::Window::new(tr(lang, "ФАЙЛЫ").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(320.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(300.0);
                ui.label(
                    RichText::new(
                        self.prefs
                            .folder_uri
                            .clone()
                            .unwrap_or_else(|| tr(lang, "ПАПКА НЕ ВЫБРАНА").to_string()),
                    )
                    .size(10.0)
                    .color(palette.dim),
                );
                ui.add_space(10.0);
                if glyph_button(ui, &tr(lang, "ВЫБРАТЬ ПАПКУ"), 10.0, &palette, true, true)
                    .clicked()
                {
                    action = Some(Action::ChooseFolder);
                }
                ui.add_space(6.0);
                let can_scan = self.scan_rx.is_none() && self.prefs.folder_uri.is_some();
                if glyph_button(
                    ui,
                    &tr(lang, "СКАНИРОВАТЬ ПАПКУ"),
                    10.0,
                    &palette,
                    true,
                    can_scan,
                )
                .clicked()
                {
                    action = Some(Action::Scan);
                }
                ui.add_space(6.0);
                if glyph_button(ui, &tr(lang, "ВЫБРАТЬ ТРЕК"), 10.0, &palette, false, true)
                    .clicked()
                {
                    action = Some(Action::ChooseTrack);
                }
            });
        if action.is_some() {
            self.show_files = false;
        }
        if !open {
            self.show_files = false;
        }
        if let Some(action) = action {
            self.apply_action(ctx, action);
        }
    }

    fn covers_window(&mut self, ctx: &egui::Context) {
        if !self.show_covers {
            return;
        }
        let palette = self.pal();
        let lang = self.lang;
        let mut open = true;
        let mut action: Option<Action> = None;
        let busy = self.cover_batch.is_some();
        egui::Window::new(tr(lang, "ОБЛОЖКИ").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(320.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(300.0);
                if glyph_button(
                    ui,
                    &tr(lang, "ОБНОВИТЬ ПРОПУЩЕННЫЕ ОБЛОЖКИ"),
                    10.0,
                    &palette,
                    true,
                    !busy,
                )
                .clicked()
                {
                    action = Some(Action::UpdateMissingCovers);
                }
                ui.add_space(6.0);
                if glyph_button(
                    ui,
                    &tr(lang, "ОБНОВИТЬ ВСЕ ОБЛОЖКИ"),
                    10.0,
                    &palette,
                    true,
                    !busy,
                )
                .clicked()
                {
                    action = Some(Action::UpdateAllCovers);
                }
                ui.add_space(6.0);
                if glyph_button(
                    ui,
                    &tr(lang, "СБРОСИТЬ К ИСХОДНЫМ"),
                    10.0,
                    &palette,
                    false,
                    true,
                )
                .clicked()
                {
                    action = Some(Action::ResetCovers);
                }
                if let Some(batch) = &self.cover_batch {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            RichText::new(format!(
                                "{} / {}",
                                batch.index.min(batch.ids.len()),
                                batch.ids.len()
                            ))
                            .size(10.0)
                            .color(palette.accent),
                        );
                    });
                }
            });
        if !open {
            self.show_covers = false;
        }
        if let Some(action) = action {
            self.apply_action(ctx, action);
        }
    }

    fn track_editor_window(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.edit_track.take() else {
            return;
        };
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let mut save = false;
        let mut cancel = false;
        let mut reset_title = false;
        let mut reset_artist = false;
        let mut open = true;
        egui::Window::new(tr(lang, "ИЗМЕНИТЬ ТРЕК").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(380.0);
                field_row(ui, &tr(lang, "НАЗВАНИЕ"), &mut state.title, &palette, false);
                ui.horizontal(|ui| {
                    if ui.small_button(tr(lang, "СБРОСИТЬ").to_string()).clicked() {
                        reset_title = true;
                    }
                    ui.label(
                        RichText::new(format!("{}: {}", tr(lang, "ТЕГ"), state.tag_title))
                            .size(9.5)
                            .color(palette.dim),
                    );
                });
                ui.add_space(6.0);
                field_row(
                    ui,
                    &tr(lang, "ИСПОЛНИТЕЛЬ"),
                    &mut state.artist,
                    &palette,
                    false,
                );
                ui.horizontal(|ui| {
                    if ui.small_button(tr(lang, "СБРОСИТЬ").to_string()).clicked() {
                        reset_artist = true;
                    }
                    ui.label(
                        RichText::new(format!("{}: {}", tr(lang, "ТЕГ"), state.tag_artist))
                            .size(9.5)
                            .color(palette.dim),
                    );
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if glyph_button(ui, &tr(lang, "СОХРАНИТЬ"), 10.0, &palette, true, true)
                        .clicked()
                    {
                        save = true;
                    }
                    if glyph_button(ui, &tr(lang, "ОТМЕНА"), 10.0, &palette, false, true).clicked()
                    {
                        cancel = true;
                    }
                });
                let _ = &body;
            });
        if reset_title {
            state.title = state.tag_title.clone();
        }
        if reset_artist {
            state.artist = state.tag_artist.clone();
        }
        if !open {
            cancel = true;
        }
        if save {
            self.edit_track = Some(state);
            self.save_track_editor();
        } else if !cancel {
            self.edit_track = Some(state);
        }
    }

    fn playlist_editor_window(&mut self, ctx: &egui::Context) {
        let Some(mut editor) = self.playlist_editor.take() else {
            return;
        };
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let mut save = false;
        let mut cancel = false;
        let mut pick_cover = false;
        let mut open = true;
        egui::Window::new(tr(lang, "ПЛЕЙЛИСТ").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(400.0);
                field_row(ui, &tr(lang, "НАЗВАНИЕ"), &mut editor.name, &palette, false);
                ui.add_space(6.0);
                field_row(
                    ui,
                    &tr(lang, "ОПИСАНИЕ"),
                    &mut editor.description,
                    &palette,
                    true,
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let texture = editor
                        .cover
                        .as_deref()
                        .and_then(|path| self.textures.get(path));
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(84.0), Sense::hover());
                    draw_cover(
                        ui.painter(),
                        rect,
                        texture,
                        &palette,
                        editor.name.len() as u64,
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(spaced(&tr(lang, "ОБЛОЖКА").to_uppercase()))
                                .size(9.0)
                                .color(palette.dim),
                        );
                        if glyph_button(
                            ui,
                            &tr(lang, "ВЫБРАТЬ ИЗОБРАЖЕНИЕ"),
                            9.0,
                            &palette,
                            false,
                            true,
                        )
                        .clicked()
                        {
                            pick_cover = true;
                        }
                        if editor.cover.is_some()
                            && ui.small_button(tr(lang, "СБРОСИТЬ").to_string()).clicked()
                        {
                            editor.cover = None;
                        }
                    });
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if glyph_button(ui, &tr(lang, "СОХРАНИТЬ"), 10.0, &palette, true, true)
                        .clicked()
                    {
                        save = true;
                    }
                    if glyph_button(ui, &tr(lang, "ОТМЕНА"), 10.0, &palette, false, true).clicked()
                    {
                        cancel = true;
                    }
                });
                let _ = &body;
            });
        if pick_cover {
            if let Some(path) = rfd::FileDialog::new()
                .set_title(tr(lang, "Выберите обложку").to_string())
                .add_filter(
                    tr(lang, "Изображения").as_ref(),
                    &["png", "jpg", "jpeg", "webp", "gif", "bmp"],
                )
                .pick_file()
            {
                if let Some(saved) = copy_cover(&path, &self.art_dir) {
                    self.attempted_covers.remove(&saved);
                    editor.cover = Some(saved);
                }
            }
        }
        if save && !editor.name.trim().is_empty() {
            if let Some(id) = editor.id {
                self.update_playlist(
                    id,
                    editor.name.clone(),
                    editor.description.clone(),
                    editor.cover.clone(),
                );
            } else {
                self.create_playlist(
                    editor.name.clone(),
                    editor.description.clone(),
                    editor.cover.clone(),
                );
            }
        } else if !cancel && open {
            self.playlist_editor = Some(PlaylistEditor { ..editor });
        }
    }

    fn add_picker_window(&mut self, ctx: &egui::Context) {
        let Some(mut picker) = self.add_picker.take() else {
            return;
        };
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);
        let mut action: Option<Action> = None;
        let mut close = false;
        let mut open = true;
        let playlist_id = picker.playlist_id;

        if let Some(track_id) = picker.track_id {
            egui::Window::new(tr(lang, "ДОБАВИТЬ В ПЛЕЙЛИСТ").to_uppercase())
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(340.0);
                    let playlists = self.playlists.clone();
                    if playlists.is_empty() {
                        ui.label(
                            RichText::new(tr(lang, "Плейлистов пока нет"))
                                .size(11.0)
                                .color(palette.dim),
                        );
                    }
                    for playlist in &playlists {
                        let (rect, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 38.0),
                            Sense::click(),
                        );
                        if response.hovered() {
                            ui.painter().rect_filled(rect, 1.0, palette.surface_high);
                        }
                        ui.painter().text(
                            Pos2::new(rect.left() + 10.0, rect.center().y - 7.0),
                            Align2::LEFT_CENTER,
                            &playlist.name,
                            FontId::new(12.0, body.clone()),
                            palette.text,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 10.0, rect.center().y + 8.0),
                            Align2::LEFT_CENTER,
                            format!("{}: {}", tr(lang, "ТРЕКОВ"), playlist.track_count),
                            FontId::new(9.0, display.clone()),
                            palette.dim,
                        );
                        if response.clicked() {
                            action = Some(Action::AddPlaylistTrack(playlist.id, track_id));
                            close = true;
                        }
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if glyph_button(ui, &tr(lang, "НОВЫЙ ПЛЕЙЛИСТ"), 9.0, &palette, false, true)
                            .clicked()
                        {
                            self.playlist_editor = Some(PlaylistEditor {
                                id: None,
                                name: String::new(),
                                description: String::new(),
                                cover: None,
                            });
                            close = true;
                        }
                    });
                });
        } else if let Some(playlist_id) = playlist_id {
            let mut query = picker.search.clone();
            egui::Window::new(tr(lang, "ДОБАВИТЬ ТРЕКИ").to_uppercase())
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(460.0)
                .default_height(480.0)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [ui.available_width() - 8.0, 22.0],
                            egui::TextEdit::singleline(&mut query)
                                .hint_text(tr(lang, "ПОИСК").to_string()),
                        );
                    });
                    ui.add_space(6.0);
                    let existing: Vec<i64> = self
                        .db
                        .as_ref()
                        .map(|db| db.playlist_track_ids(playlist_id))
                        .unwrap_or_default();
                    let prepared = SearchQuery::new(&query);
                    let tracks: Vec<Track> = self
                        .tracks
                        .iter()
                        .filter(|t| !existing.contains(&t.id) && t.matches_query(&prepared))
                        .cloned()
                        .collect();
                    ScrollArea::vertical()
                        .id_salt("picker_tracks")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for track in &tracks {
                                let (rect, response) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 40.0),
                                    Sense::click(),
                                );
                                if response.hovered() {
                                    ui.painter().rect_filled(rect, 1.0, palette.surface_high);
                                }
                                ui.painter().text(
                                    Pos2::new(rect.left() + 8.0, rect.center().y - 7.0),
                                    Align2::LEFT_CENTER,
                                    track.effective_title(),
                                    FontId::new(11.5, body.clone()),
                                    palette.text,
                                );
                                ui.painter().text(
                                    Pos2::new(rect.left() + 8.0, rect.center().y + 8.0),
                                    Align2::LEFT_CENTER,
                                    track.effective_artist(),
                                    FontId::new(9.5, body.clone()),
                                    palette.gray,
                                );
                                let plus = Rect::from_center_size(
                                    Pos2::new(rect.right() - 18.0, rect.center().y),
                                    Vec2::splat(22.0),
                                );
                                icon_painter(
                                    ui.painter(),
                                    plus.shrink(5.0),
                                    Icon::Plus,
                                    palette.accent,
                                );
                                if response.clicked() {
                                    action =
                                        Some(Action::AddTrackToPlaylist(playlist_id, track.id));
                                }
                            }
                        });
                });
            picker.search = query;
        }

        if let Some(action) = action {
            self.add_picker = Some(picker);
            self.apply_action(ctx, action);
        } else if !close && open {
            self.add_picker = Some(picker);
        }
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(confirm) = self.confirm.take() else {
            return;
        };
        let palette = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let mut yes = false;
        let mut no = false;
        let mut open = true;
        egui::Window::new(tr(lang, &confirm.title).to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(
                    RichText::new(tr(lang, &confirm.message))
                        .font(FontId::new(13.0, display.clone()))
                        .color(palette.text),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if glyph_button(ui, &tr(lang, &confirm.label), 10.0, &palette, true, true)
                        .clicked()
                    {
                        yes = true;
                    }
                    if glyph_button(ui, &tr(lang, "ОТМЕНА"), 10.0, &palette, false, true).clicked()
                    {
                        no = true;
                    }
                });
                let _ = &body;
            });
        if yes {
            match confirm.kind {
                ConfirmKind::DeleteTracks(ids) => self.delete_tracks(ids),
                ConfirmKind::RemoveFavorites(ids) => self.remove_favorites(ids),
                ConfirmKind::RemoveFromPlaylist(playlist_id, ids) => {
                    self.remove_from_playlist(playlist_id, ids)
                }
                ConfirmKind::DeletePlaylist(id) => self.delete_playlist(id),
                ConfirmKind::DeleteAlbums(keys) => self.delete_albums(keys),
                ConfirmKind::DeleteTheme(id) => {
                    self.delete_custom_theme(&id);
                    self.notify("ТЕМА УДАЛЕНА");
                }
            }
        } else if !no && open {
            self.confirm = Some(confirm);
        }
    }

    fn theme_editor_window(&mut self, ctx: &egui::Context) {
        let Some(mut editor) = self.theme_editor.take() else {
            return;
        };
        let palette = self.pal();
        let lang = self.lang;
        let mut save = false;
        let mut cancel = false;
        let mut open = true;
        egui::Window::new(if editor.id.is_some() {
            tr(lang, "РЕДАКТИРОВАТЬ ТЕМУ").to_uppercase()
        } else {
            tr(lang, "СОЗДАТЬ ТЕМУ").to_uppercase()
        })
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_min_width(420.0);
            field_row(ui, &tr(lang, "НАЗВАНИЕ"), &mut editor.name, &palette, false);
            ui.add_space(8.0);
            // Строки палитры как в мобильной версии: образец цвета, название
            // и текущий hex. Клик по строке открывает окно выбора цвета.
            let slots = editor.palette.slots();
            for (index, (name, color)) in slots.iter().enumerate() {
                let row = ui
                    .horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 2.0, *color);
                        ui.painter().rect_stroke(
                            rect,
                            2.0,
                            egui::Stroke::new(1.0_f32, palette.line),
                        );
                        ui.label(
                            RichText::new(spaced(&tr(lang, name).to_uppercase()))
                                .size(9.0)
                                .color(palette.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "#{:02X}{:02X}{:02X}",
                                    color.r(),
                                    color.g(),
                                    color.b()
                                ))
                                .size(9.0)
                                .color(palette.dim),
                            );
                        });
                    })
                    .response;
                // Вся строка кликабельна, как ColorSlotRow в мобильной версии.
                if row.interact(egui::Sense::click()).clicked() {
                    editor.editing = Some(index);
                }
                ui.add_space(2.0);
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if glyph_button(ui, &tr(lang, "СОХРАНИТЬ"), 10.0, &palette, true, true).clicked()
                {
                    save = true;
                }
                if glyph_button(ui, &tr(lang, "ОТМЕНА"), 10.0, &palette, false, true).clicked()
                {
                    cancel = true;
                }
            });
        });
        // Окно палитры выбранного слота.
        if let Some(index) = editor.editing {
            let slots = editor.palette.slots();
            if let Some((name, color)) = slots.get(index).copied() {
                let mut open = true;
                let mut edited: Option<Color32> = None;
                egui::Window::new(tr(lang, name).to_uppercase())
                    .open(&mut open)
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, 40.0))
                    .show(ctx, |ui| {
                        ui.set_min_width(300.0);
                        edited = crate::widgets::color_channels_editor(ui, color, &palette);
                    });
                if let Some(color) = edited {
                    editor.palette = editor.palette.with_slot(index, color);
                }
                if !open {
                    editor.editing = None;
                }
            } else {
                editor.editing = None;
            }
        }
        if save {
            let name = if editor.name.trim().is_empty() {
                "PRESET".to_string()
            } else {
                editor.name.clone()
            };
            self.save_theme_custom(editor.id, name, editor.palette);
        } else if !cancel && open {
            self.theme_editor = Some(ThemeEditor {
                id: editor.id,
                name: editor.name,
                palette: editor.palette,
                editing: editor.editing,
            });
        }
    }

    fn lyrics_window(&mut self, ctx: &egui::Context) {
        if !self.show_lyrics {
            return;
        }
        let palette = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let body = self.fam(FontPurpose::Body);
        let Some(track_id) = self.lyrics_track else {
            self.show_lyrics = false;
            return;
        };
        let title = self
            .track_by_id(track_id)
            .map(|t| t.effective_title())
            .unwrap_or_default();
        let position = self.player.position_ms();
        let lyrics = self.lyrics.clone();
        let loading = self.lyrics_loading;
        let quotes = self.lyric_quotes.clone();
        let saved = self.lyrics_saved_lines();
        let selected = self.lyrics_selected.clone();
        let show_quotes = self.lyrics_show_quotes;
        let notice = self
            .lyrics_notice
            .as_ref()
            .filter(|(until, _)| *until > Instant::now())
            .map(|(_, text)| text.clone());
        if self
            .lyrics_notice
            .as_ref()
            .is_some_and(|(until, _)| *until <= Instant::now())
        {
            self.lyrics_notice = None;
        }
        if notice.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        let mut seek: Option<i64> = None;
        let mut retry = false;
        let mut open_quotes = false;
        let mut back_to_lyrics = false;
        let mut toggle: Option<usize> = None;
        let mut clear_selection = false;
        let mut copy_text: Option<String> = None;
        let mut add_quote: Option<Vec<QuoteLine>> = None;
        let mut remove_lines: Option<Vec<i64>> = None;
        let mut delete_quote: Option<i64> = None;
        let mut open_quote_image: Option<usize> = None;
        let mut open = true;

        egui::Window::new(tr(lang, "ТЕКСТ").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(620.0, 640.0))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(title.clone())
                                .font(FontId::new(16.0, display.clone()))
                                .color(palette.text),
                        );
                        ui.label(
                            RichText::new(spaced(&tr(lang, "ТЕКСТ").to_uppercase()))
                                .size(9.0)
                                .color(palette.dim),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !show_quotes
                            && glyph_button(
                                ui,
                                &format!("{} · {}", tr(lang, "ЦИТАТЫ"), quotes.len()),
                                9.0,
                                &palette,
                                false,
                                true,
                            )
                            .clicked()
                        {
                            open_quotes = true;
                        }
                    });
                });
                ui.add_space(8.0);
                divider(ui, &palette);
                ui.add_space(8.0);

                if show_quotes {
                    if quotes.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(
                                RichText::new(tr(lang, "НЕТ СОХРАНЁННЫХ ЦИТАТ"))
                                    .font(FontId::new(15.0, display.clone()))
                                    .color(palette.gray),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Выделите строку правой кнопкой и добавьте её в цитаты.",
                                ))
                                .size(10.0)
                                .color(palette.dim),
                            );
                        });
                    } else {
                        ScrollArea::vertical()
                            .id_salt("lyrics_quotes")
                            .auto_shrink([false, false])
                            .max_height((ui.available_height() - 70.0).max(120.0))
                            .show(ui, |ui| {
                                for (quote_index, quote) in quotes.iter().enumerate() {
                                    ui.add_space(8.0);
                                    ui.horizontal_top(|ui| {
                                        let width = (ui.available_width() - 250.0).max(80.0);
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(width, 0.0),
                                            egui::Layout::top_down(egui::Align::LEFT),
                                            |ui| {
                                                let response = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(quote.text())
                                                            .font(FontId::new(13.0, body.clone()))
                                                            .color(palette.text),
                                                    )
                                                    .sense(Sense::click()),
                                                );
                                                if response.clicked() {
                                                    if quote.time_ms() > 0 {
                                                        seek = Some(quote.time_ms());
                                                    }
                                                    back_to_lyrics = true;
                                                }
                                                if quote.time_ms() > 0 {
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        RichText::new(format_duration(
                                                            quote.time_ms(),
                                                        ))
                                                        .font(FontId::new(9.0, display.clone()))
                                                        .color(palette.accent),
                                                    );
                                                }
                                            },
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Min),
                                            |ui| {
                                                if glyph_button(
                                                    ui,
                                                    &tr(lang, "УДАЛИТЬ"),
                                                    8.0,
                                                    &palette,
                                                    false,
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    delete_quote = Some(quote.id);
                                                }
                                                if glyph_button(
                                                    ui,
                                                    &tr(lang, "КОПИРОВАТЬ"),
                                                    8.0,
                                                    &palette,
                                                    false,
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    copy_text = Some(quote.text());
                                                }
                                                if glyph_button(
                                                    ui,
                                                    &tr(lang, "КАРТИНКА"),
                                                    8.0,
                                                    &palette,
                                                    false,
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    open_quote_image =
                                                        Some(quote_index);
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                    divider(ui, &palette);
                                }
                            });
                    }
                } else {
                    let Some(lyrics) = lyrics.clone() else {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            if loading {
                                loading_dots(ui, &palette);
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(tr(lang, "Ищем текст в интернете."))
                                        .size(10.0)
                                        .color(palette.dim),
                                );
                            } else {
                                ui.label(
                                    RichText::new(tr(lang, "ТЕКСТ НЕ НАЙДЕН"))
                                        .font(FontId::new(16.0, display.clone()))
                                        .color(palette.gray),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Положите файл .lrc рядом с аудиофайлом или повторите поиск.",
                                    ))
                                    .size(10.0)
                                    .color(palette.dim),
                                );
                            }
                        });
                        if !loading {
                            ui.add_space(12.0);
                            if glyph_button(ui, &tr(lang, "ПОВТОРИТЬ"), 9.0, &palette, true, true)
                                .clicked()
                            {
                                retry = true;
                            }
                        }
                        return;
                    };
                    let mut active_index = None;
                    if lyrics.synced {
                        for (index, line) in lyrics.lines.iter().enumerate() {
                            if line.time_ms <= position {
                                active_index = Some(index);
                            } else {
                                break;
                            }
                        }
                    }
                    // Сколько пользователь не трогал прокрутку.
                    let idle_for = self
                        .lyrics_manual_at
                        .map(|at| at.elapsed())
                        .unwrap_or_default();
                    const FOLLOW_RESUME_IDLE: std::time::Duration =
                        std::time::Duration::from_secs(10);
                    let follow = self.lyrics_follow || idle_for >= FOLLOW_RESUME_IDLE;
                    let previous_offset = self.lyrics_manual_offset;
                    let previous_active = self.lyrics_prev_active;
                    let mut scroll_top = 0.0f32;
                    let mut active_top: Option<f32> = None;
                    let mut active_bottom: Option<f32> = None;
                    let scroll = ScrollArea::vertical()
                        // id включает трек: при открытии текста другой песни
                        // прокрутка начинается с начала, а не с прежней позиции.
                        .id_salt(("lyrics_scroll", self.lyrics_track))
                        .auto_shrink([false, false])
                        .max_height((ui.available_height() - 70.0).max(120.0))
                        .show(ui, |ui| {
                            scroll_top = ui.min_rect().top();
                            for (index, line) in lyrics.lines.iter().enumerate() {
                                let instrumental = line.text.trim().is_empty();
                                let is_selected = selected.contains(&index);
                                let is_saved = saved.contains(&(index as i64));
                                let active = active_index == Some(index);
                                let text = if instrumental {
                                    "♪".to_string()
                                } else {
                                    line.text.clone()
                                };
                                let color = if instrumental {
                                    if active { palette.accent } else { palette.dim }
                                } else if is_selected {
                                    palette.text
                                } else if active {
                                    palette.accent
                                } else if is_saved {
                                    palette.text
                                } else if lyrics.synced {
                                    palette.gray
                                } else {
                                    palette.text
                                };
                                let background = if is_selected {
                                    egui::Color32::from_rgba_unmultiplied(
                                        palette.text.r(),
                                        palette.text.g(),
                                        palette.text.b(),
                                        26,
                                    )
                                } else if is_saved {
                                    egui::Color32::from_rgba_unmultiplied(
                                        palette.accent.r(),
                                        palette.accent.g(),
                                        palette.accent.b(),
                                        18,
                                    )
                                } else {
                                    egui::Color32::TRANSPARENT
                                };
                                let vertical = if lyrics.synced {
                                    if instrumental { 8.0 } else { 5.0 }
                                } else {
                                    1.0
                                };
                                let frame = egui::Frame::none()
                                    .fill(background)
                                    .inner_margin(Margin {
                                        left: 10.0,
                                        right: 6.0,
                                        top: vertical,
                                        bottom: vertical,
                                    });
                                let inner = frame.show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(text)
                                                .font(FontId::new(13.0, body.clone()))
                                                .color(color),
                                        )
                                        .wrap(),
                                    );
                                });
                                let response = inner.response.interact(Sense::click());
                                if is_selected || is_saved {
                                    let bar_color = if is_selected {
                                        palette.text
                                    } else {
                                        palette.accent
                                    };
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(
                                            response.rect.left_top(),
                                            Vec2::new(2.0, response.rect.height()),
                                        ),
                                        0.0,
                                        bar_color,
                                    );
                                }
                                let toggling = response.secondary_clicked()
                                    || (response.clicked() && !selected.is_empty());
                                if toggling && !instrumental {
                                    toggle = Some(index);
                                } else if response.clicked()
                                    && !instrumental
                                    && line.time_ms >= 0
                                {
                                    seek = Some(line.time_ms);
                                }
                                if active {
                                    // Запоминаем границы активной строки в координатах контента.
                                    active_top = Some(response.rect.top() - scroll_top);
                                    active_bottom = Some(response.rect.bottom() - scroll_top);
                                    if follow && selected.is_empty() {
                                        ui.scroll_to_rect(response.rect, Some(egui::Align::Center));
                                    }
                                }
                            }
                        });
                    // Реагируем на ручную прокрутку пользователя.
                    let new_offset = scroll.state.offset.y;
                    let viewport_height = scroll.inner_rect.height();
                    let user_scrolled = (new_offset - previous_offset).abs() > 0.5
                        && ui.input(|i| i.raw_scroll_delta.y.abs() > 0.0
                            || i.pointer.is_decidedly_dragging());
                    if user_scrolled {
                        self.lyrics_follow = false;
                        self.lyrics_manual_at = Some(Instant::now());
                        self.lyrics_manual_offset = new_offset;
                    } else if self.lyrics_follow {
                        self.lyrics_manual_offset = new_offset;
                    }
                    // Активная строка дошла до того места, где остановился
                    // пользователь, — снова следуем за ней, даже если 10 с ещё
                    // не прошли. Ждём смены строки, чтобы не спорить с одной и той же.
                    let active_changed = previous_active != active_index;
                    let follow_after_idle = self
                        .lyrics_manual_at
                        .map(|at| at.elapsed() >= FOLLOW_RESUME_IDLE)
                        .unwrap_or(false);
                    let reached_user = active_changed
                        && active_bottom
                            .map(|bottom| bottom >= self.lyrics_manual_offset)
                            .unwrap_or(false)
                        && active_top
                            .map(|top| top <= self.lyrics_manual_offset + viewport_height)
                            .unwrap_or(false);
                    if !self.lyrics_follow && (follow_after_idle || reached_user) {
                        self.lyrics_follow = true;
                        self.lyrics_manual_at = None;
                    }
                    self.lyrics_prev_active = active_index;
                    // Пока ждём возврата автопрокрутки, окно должно просыпаться
                    // само — иначе таймер 10 с не сработает при паузе.
                    if !self.lyrics_follow && self.lyrics_manual_at.is_some() {
                        let left = FOLLOW_RESUME_IDLE.saturating_sub(idle_for);
                        ctx.request_repaint_after(left.max(std::time::Duration::from_millis(100)));
                    }
                }

                if let Some(text) = &notice {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr(lang, text).to_string())
                            .font(FontId::new(9.0, display.clone()))
                            .color(palette.accent),
                    );
                }
                ui.add_space(8.0);
                if !selected.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{}: {}", tr(lang, "ВЫБРАНО"), selected.len()))
                                .font(FontId::new(10.0, display.clone()))
                                .color(palette.accent),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if glyph_button(ui, &tr(lang, "ОТМЕНА"), 9.0, &palette, false, true)
                                .clicked()
                            {
                                clear_selection = true;
                            }
                            let selected_lines: Vec<(usize, &LyricLine)> = lyrics
                                .as_ref()
                                .map(|lyrics| {
                                    selected
                                        .iter()
                                        .filter_map(|index| {
                                            lyrics.lines.get(*index).map(|line| (*index, line))
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            let all_saved = !selected_lines.is_empty()
                                && selected_lines.iter().all(|(index, _)| {
                                    saved.contains(&(*index as i64))
                                });
                            if all_saved {
                                if glyph_button(
                                    ui,
                                    &tr(lang, "УБРАТЬ"),
                                    9.0,
                                    &palette,
                                    false,
                                    true,
                                )
                                .clicked()
                                {
                                    remove_lines = Some(
                                        selected_lines
                                            .iter()
                                            .map(|(index, _)| *index as i64)
                                            .collect(),
                                    );
                                }
                            } else if glyph_button(
                                ui,
                                &tr(lang, "В ЦИТАТЫ"),
                                9.0,
                                &palette,
                                true,
                                true,
                            )
                            .clicked()
                            {
                                add_quote = Some(
                                    selected_lines
                                        .iter()
                                        .map(|(index, line)| QuoteLine {
                                            line_index: *index as i64,
                                            text: line.text.clone(),
                                            time_ms: line.time_ms.max(0),
                                        })
                                        .collect(),
                                );
                            }
                            if glyph_button(
                                ui,
                                &tr(lang, "КОПИРОВАТЬ"),
                                9.0,
                                &palette,
                                false,
                                true,
                            )
                            .clicked()
                            {
                                let text = selected_lines
                                    .iter()
                                    .map(|(_, line)| line.text.clone())
                                    .collect::<Vec<_>>()
                                    .join("\n");
                                if !text.trim().is_empty() {
                                    copy_text = Some(text);
                                }
                            }
                        });
                    });
                } else if show_quotes {
                    if glyph_button(ui, &tr(lang, "К ТЕКСТУ"), 9.0, &palette, false, true)
                        .clicked()
                    {
                        back_to_lyrics = true;
                    }
                }
            });

        if open_quotes {
            self.lyrics_show_quotes = true;
            self.lyrics_selected.clear();
        }
        if back_to_lyrics {
            self.lyrics_show_quotes = false;
        }
        if clear_selection {
            self.lyrics_selected.clear();
        }
        if let Some(index) = toggle {
            if self.lyrics_selected.contains(&index) {
                self.lyrics_selected.remove(&index);
            } else {
                self.lyrics_selected.insert(index);
            }
        }
        if let Some(text) = copy_text {
            ctx.copy_text(text);
            self.lyrics_notice("СКОПИРОВАНО");
        }
        if let Some(indices) = remove_lines {
            self.remove_lyric_highlights(indices);
        }
        if let Some(lines) = add_quote {
            self.save_lyric_quote(lines);
        }
        if let Some(quote_id) = delete_quote {
            self.delete_lyric_quote(quote_id);
        }
        if !open {
            self.show_lyrics = false;
            self.lyrics_selected.clear();
            self.lyrics_show_quotes = false;
            self.lyrics_notice = None;
        }
        if retry {
            self.lyrics = None;
            self.request_lyrics(track_id);
        }
        if let Some(position) = seek {
            self.player.seek_ms(position);
        }
        if let Some(index) = open_quote_image {
            self.quote_image = Some(index);
            self.quote_preview = None;
            self.quote_preview_key.clear();
            self.quote_notice = None;
        }
    }

    /// Окно «картинка цитаты»: превью 1:1, выбор шрифта и размера, сохранение в файл.
    fn quote_image_window(&mut self, ctx: &egui::Context) {
        let Some(index) = self.quote_image else {
            return;
        };
        let Some(quote) = self.lyric_quotes.get(index).cloned() else {
            self.quote_image = None;
            return;
        };
        let Some(track_id) = self.lyrics_track else {
            self.quote_image = None;
            return;
        };
        let Some(track) = self.track_by_id(track_id).cloned() else {
            self.quote_image = None;
            return;
        };

        let palette = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let mut open = true;

        // Варианты шрифта: роли приложения плюс пользовательские файлы.
        let mut font_options: Vec<(String, String)> = vec![
            ("body".into(), tr(lang, "ОСНОВНОЙ").to_string()),
            ("display".into(), tr(lang, "ЗАГОЛОВКИ").to_string()),
            ("brand".into(), tr(lang, "БРЕНД").to_string()),
            ("system".into(), tr(lang, "СИСТЕМНЫЙ").to_string()),
        ];
        for name in self.user_fonts() {
            font_options.push((name.clone(), name.to_uppercase()));
        }
        if !font_options
            .iter()
            .any(|(id, _)| *id == self.prefs.quote_font)
        {
            self.prefs.quote_font = "body".into();
        }
        let size = crate::quote_card::QuoteSize::from_name(&self.prefs.quote_size);

        // Ключ кэша: меняем настройки — перерисовываем превью.
        let key = format!(
            "{}|{}|{}|{}|{}|{}",
            quote.id,
            self.prefs.quote_font,
            self.prefs.quote_size,
            self.prefs.palette[0],
            self.prefs.palette[3],
            track.artwork.as_deref().unwrap_or("")
        );
        if self.quote_preview_key != key {
            if let Some(image) = self.build_quote_card(&quote, &track, size) {
                let egui_image = egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    image.as_raw(),
                );
                self.quote_preview = Some(ctx.load_texture(
                    "quote_card_preview",
                    egui_image,
                    egui::TextureOptions::LINEAR,
                ));
            } else {
                self.quote_preview = None;
            }
            self.quote_preview_key = key;
        }

        egui::Window::new(tr(lang, "КАРТИНКА ЦИТАТЫ").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(spaced(&tr(lang, "КАРТИНКА ЦИТАТЫ").to_uppercase()))
                            .size(9.0)
                            .color(palette.dim),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("1:1 · 1080").size(9.0).color(palette.dim));
                    });
                });
                ui.add_space(8.0);
                // Превью.
                ui.vertical_centered(|ui| {
                    let side = 300.0;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
                    ui.painter().rect_filled(rect, 1.0, palette.background);
                    if let Some(texture) = &self.quote_preview {
                        ui.painter().image(
                            texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    } else {
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            tr(lang, "НЕ УДАЛОСЬ ПОСТРОИТЬ КАРТИНКУ"),
                            FontId::new(9.0, display.clone()),
                            palette.dim,
                        );
                    }
                    ui.painter()
                        .rect_stroke(rect, 1.0, Stroke::new(1.0_f32, palette.line));
                });
                ui.add_space(10.0);

                ui.label(
                    RichText::new(spaced(&tr(lang, "ШРИФТ").to_uppercase()))
                        .size(9.0)
                        .color(palette.dim),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (id, label) in &font_options {
                        let active = self.prefs.quote_font == *id;
                        if glyph_button(ui, label, 9.0, &palette, active, true).clicked() {
                            self.prefs.quote_font = id.clone();
                            self.save_prefs();
                        }
                    }
                });
                ui.add_space(8.0);

                ui.label(
                    RichText::new(spaced(&tr(lang, "РАЗМЕР").to_uppercase()))
                        .size(9.0)
                        .color(palette.dim),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for option in [
                        crate::quote_card::QuoteSize::Small,
                        crate::quote_card::QuoteSize::Medium,
                        crate::quote_card::QuoteSize::Large,
                    ] {
                        let active = size == option;
                        if glyph_button(ui, option.label(), 9.0, &palette, active, true).clicked() {
                            self.prefs.quote_size = option.label().to_string();
                            self.save_prefs();
                        }
                    }
                });

                if let Some(notice) = &self.quote_notice {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(notice.clone())
                            .size(9.0)
                            .color(palette.accent),
                    );
                }

                ui.add_space(12.0);
                if glyph_button_full(
                    ui,
                    &tr(lang, "СОХРАНИТЬ КАРТИНКУ"),
                    10.0,
                    &palette,
                    true,
                    self.quote_preview.is_some(),
                )
                .clicked()
                {
                    self.save_quote_card(&quote, &track, size);
                }
            });

        if !open {
            self.quote_image = None;
            self.quote_preview = None;
            self.quote_preview_key.clear();
            self.quote_notice = None;
        }
    }

    /// Путь к файлу шрифта для роли или имени пользовательского шрифта.
    fn quote_font_path(&self, id: &str) -> Option<std::path::PathBuf> {
        match id {
            "body" => self.resolve_font_path(&self.prefs.font_body),
            "display" => self.resolve_font_path(&self.prefs.font_display),
            "brand" => self.resolve_font_path(&self.prefs.font_brand),
            "system" => self.resolve_font_path("system"),
            other => self.resolve_font_path(other),
        }
    }

    /// Ищет файл шрифта: встроенный в `assets/fonts` или в каталоге пользователя.
    fn resolve_font_path(&self, id: &str) -> Option<std::path::PathBuf> {
        let bundled = match id {
            "doto" => Some("doto.ttf"),
            "pixel" => Some("pixelify.ttf"),
            "grotesk" => Some("grotesk.ttf"),
            _ => None,
        };
        if let Some(file) = bundled {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/fonts")
                .join(file);
            if path.exists() {
                return Some(path);
            }
        }
        // Пользовательский шрифт или системный — ищем по имени файла.
        let dir = crate::user_fonts_dir();
        for ext in ["ttf", "otf", "ttc"] {
            let path = dir.join(format!("{id}.{ext}"));
            if path.exists() {
                return Some(path);
            }
        }
        // Системный шрифт Windows как последний вариант.
        if id == "system" {
            for candidate in ["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"] {
                let path = std::path::PathBuf::from(candidate);
                if path.exists() {
                    return Some(path);
                }
            }
        }
        None
    }

    /// Строит картинку цитаты в текущих настройках.
    fn build_quote_card(
        &self,
        quote: &LyricQuote,
        track: &Track,
        size: crate::quote_card::QuoteSize,
    ) -> Option<image::RgbaImage> {
        let quote_path = self.quote_font_path(&self.prefs.quote_font)?;
        let title_id = self.prefs.font_display.clone();
        let title_path = self.resolve_font_path(&title_id)?;
        let quote_font = crate::quote_card::load_font(&quote_path)?;
        let title_font = crate::quote_card::load_font(&title_path)?;
        // Запасные шрифты: в Doto и Grotesk нет кириллицы, в Pixelify — CJK.
        // Берём набор, где глифы точно есть, иначе вместо букв будут квадраты.
        let mut fallbacks: Vec<ab_glyph::FontArc> = Vec::new();
        for candidate in [
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/msyh.ttc",
            "C:/Windows/Fonts/YuGothR.ttc",
            "C:/Windows/Fonts/malgun.ttf",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ] {
            let path = std::path::PathBuf::from(candidate);
            if let Some(font) = crate::quote_card::load_font(&path) {
                fallbacks.push(font);
            }
        }
        // Дополнительно — пользовательские шрифты (могут содержать кириллицу).
        for name in self.user_fonts() {
            if let Some(path) = self.resolve_font_path(&name) {
                if let Some(font) = crate::quote_card::load_font(&path) {
                    fallbacks.push(font);
                }
            }
        }
        let palette = self.theme.palette();
        let spec = crate::quote_card::CardSpec {
            quote: &quote.text(),
            title: &track.effective_title(),
            artist: &track.effective_artist(),
            artwork: track.artwork.as_deref(),
            quote_font: &quote_font,
            fallbacks: &fallbacks,
            title_font: &title_font,
            size,
            background: [
                palette.background.r(),
                palette.background.g(),
                palette.background.b(),
            ],
            text: [palette.text.r(), palette.text.g(), palette.text.b()],
            accent: [palette.accent.r(), palette.accent.g(), palette.accent.b()],
        };
        Some(crate::quote_card::render(&spec))
    }

    /// Спрашивает путь и сохраняет картинку цитаты в PNG.
    fn save_quote_card(
        &mut self,
        quote: &LyricQuote,
        track: &Track,
        size: crate::quote_card::QuoteSize,
    ) {
        let Some(image) = self.build_quote_card(quote, track, size) else {
            self.quote_notice = Some(tr(self.lang, "НЕ УДАЛОСЬ ПОСТРОИТЬ КАРТИНКУ").to_string());
            return;
        };
        let default_name = format!(
            "pixton-quote-{}-{}.png",
            sanitize_file_part(&track.effective_title()),
            sanitize_file_part(&track.effective_artist())
        );
        let Some(path) = rfd::FileDialog::new()
            .set_title(tr(self.lang, "СОХРАНИТЬ КАРТИНКУ").to_string())
            .set_file_name(&default_name)
            .add_filter("PNG", &["png"])
            .save_file()
        else {
            return;
        };
        match image.save(&path) {
            Ok(()) => {
                self.quote_notice = Some(format!(
                    "{}: {}",
                    tr(self.lang, "СОХРАНЕНО"),
                    path.display()
                ));
            }
            Err(_) => {
                self.quote_notice =
                    Some(tr(self.lang, "НЕ УДАЛОСЬ СОХРАНИТЬ КАРТИНКУ").to_string());
            }
        }
    }

    pub(crate) fn toast_ui(&mut self, ctx: &egui::Context) {
        self.toasts.retain(|toast| toast.until > Instant::now());
        if self.toasts.is_empty() {
            return;
        }
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let now = Instant::now();
        for (index, toast) in self.toasts.iter().enumerate() {
            let remaining = toast.until.saturating_duration_since(now).as_secs_f32();
            let alpha = remaining.min(0.35) / 0.35;
            let mut color = palette.text;
            color = egui::Color32::from_rgba_unmultiplied(
                color.r(),
                color.g(),
                color.b(),
                (255.0 * alpha) as u8,
            );
            let text = tr(lang, &toast.text).to_string();
            egui::Area::new(Id::new(("toast", index)))
                .order(Order::Tooltip)
                .anchor(
                    Align2::RIGHT_BOTTOM,
                    Vec2::new(-22.0, -22.0 - index as f32 * 40.0),
                )
                .show(ctx, |ui| {
                    Frame::none()
                        .fill(palette.surface_high)
                        .stroke(Stroke::new(1.0_f32, palette.line))
                        .inner_margin(Margin::symmetric(14.0, 8.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(text)
                                    .font(FontId::new(11.0, body.clone()))
                                    .color(color),
                            );
                        });
                });
        }
    }
}
