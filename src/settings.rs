use crate::app::{Action, FontPurpose, PixtonApp, SettingsPage};
use crate::i18n::{tr, Lang};
use crate::theme::{builtin_presets, Palette};
use crate::widgets::*;
use eframe::egui::{
    self, Color32, FontFamily, FontId, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

fn page_label(page: SettingsPage) -> &'static str {
    match page {
        SettingsPage::Main => "ОСНОВНЫЕ",
        SettingsPage::Theme => "ТЕМА",
        SettingsPage::Fonts => "ШРИФТЫ",
        SettingsPage::Language => "ЯЗЫК",
        SettingsPage::About => "О ПРОГРАММЕ",
    }
}

impl PixtonApp {
    pub(crate) fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);
        let mut actions: Vec<Action> = Vec::new();
        let mut open = true;

        egui::Window::new(spaced(&tr(lang, "НАСТРОЙКИ")))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(Vec2::new(880.0, 620.0))
            .min_width(600.0)
            .min_height(420.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(180.0);
                        ui.set_max_width(180.0);
                        ui.add_space(2.0);
                        for page in [
                            SettingsPage::Main,
                            SettingsPage::Theme,
                            SettingsPage::Fonts,
                            SettingsPage::Language,
                            SettingsPage::About,
                        ] {
                            let active = self.settings_page == page;
                            let (rect, response) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 32.0),
                                Sense::click(),
                            );
                            let fill = if active || response.hovered() {
                                palette.surface_high
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().rect_filled(rect, 1.0, fill);
                            if active {
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(
                                        rect.left_top(),
                                        Vec2::new(2.0, rect.height()),
                                    ),
                                    0.0,
                                    palette.accent,
                                );
                            }
                            ui.painter().text(
                                egui::Pos2::new(rect.left() + 12.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                spaced(&tr(lang, page_label(page))),
                                FontId::new(10.0, body.clone()),
                                if active { palette.accent } else { palette.gray },
                            );
                            if response.clicked() {
                                self.settings_page = page;
                            }
                        }
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if self.settings_page != SettingsPage::Main
                                && icon_button(
                                    ui,
                                    Icon::Back,
                                    28.0,
                                    &palette,
                                    palette.text,
                                    None,
                                    false,
                                )
                                .clicked()
                            {
                                self.settings_page = SettingsPage::Main;
                            }
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(spaced(&tr(lang, page_label(self.settings_page))))
                                    .font(FontId::new(20.0, display.clone()))
                                    .color(palette.text),
                            );
                        });
                        ui.add_space(8.0);
                        divider(ui, &palette);
                        ui.add_space(8.0);
                        ScrollArea::vertical()
                            .id_salt("settings_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| match self.settings_page {
                                SettingsPage::Main => self.settings_main(ui, &mut actions),
                                SettingsPage::Theme => self.settings_theme(ui, &mut actions),
                                SettingsPage::Fonts => self.settings_fonts(ui),
                                SettingsPage::Language => self.settings_language(ui),
                                SettingsPage::About => {
                                    Self::settings_about(ui, lang, &body, &display, &palette)
                                }
                            });
                    });
                });
            });

        if !open {
            self.show_settings = false;
            self.settings_page = SettingsPage::Main;
        }

        let ctx_clone = ctx.clone();
        for action in actions {
            self.apply_action(&ctx_clone, action);
        }
    }

    fn settings_main(&mut self, ui: &mut Ui, _actions: &mut Vec<Action>) {
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);

        section_title(ui, &tr(lang, "ФАЙЛЫ И ОБЛОЖКИ"), &palette);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if glyph_button_icon(
                ui,
                Icon::Folder,
                &tr(lang, "ФАЙЛЫ"),
                10.0,
                &palette,
                false,
                true,
            )
            .clicked()
            {
                self.show_files = !self.show_files;
            }
            ui.add_space(8.0);
            if glyph_button_icon(
                ui,
                Icon::Image,
                &tr(lang, "ОБЛОЖКИ"),
                10.0,
                &palette,
                false,
                true,
            )
            .clicked()
            {
                self.show_covers = !self.show_covers;
            }
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                self.prefs
                    .folder_uri
                    .clone()
                    .unwrap_or_else(|| tr(lang, "ПАПКА НЕ ВЫБРАНА").to_string()),
            )
            .font(FontId::new(11.0, body.clone()))
            .color(palette.gray),
        );
        if self.scan_rx.is_some() {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    RichText::new(format!(
                        "{} · {}",
                        tr(lang, "ИДЁТ СКАНИРОВАНИЕ"),
                        self.scan_found
                    ))
                    .size(10.0)
                    .color(palette.accent),
                );
            });
        }
        if let Some(batch) = &self.cover_batch {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    RichText::new(tr(lang, "ОБНОВЛЕНИЕ ОБЛОЖЕК"))
                        .size(10.0)
                        .color(palette.dim),
                );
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
        ui.add_space(18.0);
        section_title(ui, &tr(lang, "НАСТРОЙКИ"), &palette);
        ui.add_space(6.0);
        for (page, title, subtitle) in [
            (SettingsPage::Theme, "ТЕМА", "ОФОРМЛЕНИЕ И ЦВЕТА"),
            (SettingsPage::Fonts, "ШРИФТЫ", "ОСНОВНОЙ, ЗАГОЛОВКИ, БРЕНД"),
            (SettingsPage::Language, "ЯЗЫК", "ЯЗЫК ИНТЕРФЕЙСА"),
        ] {
            if settings_row(
                ui,
                tr(lang, title).as_ref(),
                tr(lang, subtitle).as_ref(),
                &palette,
                &body,
                &display,
                lang,
            )
            .clicked()
            {
                self.settings_page = page;
            }
        }
        if settings_row(
            ui,
            tr(lang, "ЗВУК").as_ref(),
            tr(lang, "СКОРОСТЬ И ГРОМКОСТЬ").as_ref(),
            &palette,
            &body,
            &display,
            lang,
        )
        .clicked()
        {
            self.show_sound = true;
        }
        if settings_row(
            ui,
            tr(lang, "О ПРОГРАММЕ").as_ref(),
            tr(lang, "ВЕРСИЯ И ЛИЦЕНЗИИ").as_ref(),
            &palette,
            &body,
            &display,
            lang,
        )
        .clicked()
        {
            self.settings_page = SettingsPage::About;
        }
        ui.add_space(20.0);
        ui.label(
            RichText::new(spaced("PIXTONE · MADE FOR MUSIC"))
                .size(9.0)
                .color(palette.dim),
        );
    }

    fn settings_theme(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);
        section_title(ui, &tr(lang, "ТЕМЫ"), &palette);
        ui.add_space(6.0);

        let all = self.theme.all_presets();
        for preset in &all {
            let active = self.theme.preset_id == preset.id;
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::click());
            let fill = if active {
                palette.surface_high
            } else if response.hovered() {
                palette.surface
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 1.0, fill);
            ui.painter().rect_stroke(
                rect,
                1.0,
                Stroke::new(1.0_f32, if active { palette.accent } else { palette.line }),
            );
            let swatches = [
                preset.palette.background,
                preset.palette.surface_high,
                preset.palette.accent,
                preset.palette.text,
            ];
            for (index, color) in swatches.iter().enumerate() {
                let cell = egui::Rect::from_min_size(
                    egui::Pos2::new(rect.left() + 12.0 + index as f32 * 22.0, rect.top() + 14.0),
                    Vec2::splat(24.0),
                );
                ui.painter().rect_filled(cell, 1.0, *color);
                ui.painter()
                    .rect_stroke(cell, 1.0, Stroke::new(1.0_f32, palette.line));
            }
            ui.painter().text(
                egui::Pos2::new(rect.left() + 116.0, rect.center().y - 7.0),
                egui::Align2::LEFT_CENTER,
                &preset.name,
                FontId::new(12.0, body.clone()),
                if active { palette.accent } else { palette.text },
            );
            let caption = if preset.adaptive {
                tr(lang, "АДАПТИВ").to_string()
            } else if self.theme.is_custom(&preset.id) {
                tr(lang, "ПОЛЬЗОВАТЕЛЬСКАЯ").to_string()
            } else {
                tr(lang, "ВСТРОЕННАЯ").to_string()
            };
            ui.painter().text(
                egui::Pos2::new(rect.left() + 116.0, rect.center().y + 9.0),
                egui::Align2::LEFT_CENTER,
                caption,
                FontId::new(9.0, display.clone()),
                palette.dim,
            );

            let mut edit_click = false;
            let mut delete_click = false;
            if self.theme.is_custom(&preset.id) {
                let delete_rect = egui::Rect::from_center_size(
                    egui::Pos2::new(rect.right() - 22.0, rect.center().y),
                    Vec2::splat(26.0),
                );
                let edit_rect = egui::Rect::from_center_size(
                    egui::Pos2::new(rect.right() - 52.0, rect.center().y),
                    Vec2::splat(26.0),
                );
                icon_painter(
                    ui.painter(),
                    edit_rect.shrink(6.0),
                    Icon::Edit,
                    palette.gray,
                );
                icon_painter(
                    ui.painter(),
                    delete_rect.shrink(6.0),
                    Icon::Trash,
                    palette.gray,
                );
                edit_click = ui
                    .interact(
                        edit_rect,
                        ui.make_persistent_id(("edit_preset", preset.id.as_str())),
                        Sense::click(),
                    )
                    .clicked();
                delete_click = ui
                    .interact(
                        delete_rect,
                        ui.make_persistent_id(("delete_preset", preset.id.as_str())),
                        Sense::click(),
                    )
                    .clicked();
            }
            if edit_click {
                self.theme_editor = Some(crate::app::ThemeEditor {
                    id: Some(preset.id.clone()),
                    name: preset.name.clone(),
                    palette: preset.palette,
                    editing: None,
                });
            } else if delete_click {
                actions.push(Action::DeleteTheme(preset.id.clone()));
            } else if response.clicked() && !active {
                actions.push(Action::ApplyPreset(preset.id.clone()));
            }
        }

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if glyph_button(ui, &tr(lang, "СОЗДАТЬ ТЕМУ"), 10.0, &palette, true, true).clicked()
            {
                self.theme_editor = Some(crate::app::ThemeEditor {
                    id: None,
                    name: String::new(),
                    palette: palette,
                    editing: None,
                });
            }
            if glyph_button(ui, &tr(lang, "ЭКСПОРТ"), 10.0, &palette, false, true).clicked()
            {
                actions.push(Action::ExportThemes);
            }
            if glyph_button(ui, &tr(lang, "ИМПОРТ"), 10.0, &palette, false, true).clicked() {
                actions.push(Action::ImportThemes);
            }
        });
        ui.add_space(16.0);
        ui.label(
            RichText::new(tr(
                lang,
                "Тема АДАПТИВ берёт цвета из обложки текущего трека.",
            ))
            .font(FontId::new(10.0, body))
            .color(palette.dim),
        );
        let _ = builtin_presets;
    }

    fn settings_fonts(&mut self, ui: &mut Ui) {
        let palette = self.pal();
        let lang = self.lang;
        let user_fonts = self.user_fonts();
        let mut options: Vec<(String, String)> = vec![
            ("doto".into(), tr(lang, "DOTO").to_string()),
            ("pixel".into(), tr(lang, "PIXEL").to_string()),
            ("grotesk".into(), tr(lang, "GROTESK").to_string()),
            ("system".into(), tr(lang, "СИСТЕМНЫЙ").to_string()),
        ];
        for name in &user_fonts {
            options.push((name.clone(), name.to_uppercase()));
        }
        let mut install = false;
        let mut remove: Option<String> = None;
        for (purpose, title) in [
            (FontPurpose::Body, "ОСНОВНОЙ"),
            (FontPurpose::Display, "ЗАГОЛОВКИ"),
            (FontPurpose::Brand, "БРЕНД"),
        ] {
            section_title(ui, &tr(lang, title), &palette);
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let current = match purpose {
                    FontPurpose::Body => self.prefs.font_body.clone(),
                    FontPurpose::Display => self.prefs.font_display.clone(),
                    FontPurpose::Brand => self.prefs.font_brand.clone(),
                };
                for (id, label) in &options {
                    let active = current == *id;
                    if glyph_button(ui, label, 10.0, &palette, active, true).clicked() {
                        match purpose {
                            FontPurpose::Body => self.prefs.font_body = id.clone(),
                            FontPurpose::Display => self.prefs.font_display = id.clone(),
                            FontPurpose::Brand => self.prefs.font_brand = id.clone(),
                        }
                        self.save_prefs();
                        ui.ctx().request_repaint();
                    }
                }
            });
            ui.add_space(10.0);
        }

        section_title(ui, &tr(lang, "СВОИ ШРИФТЫ"), &palette);
        ui.add_space(6.0);
        let mut reset = false;
        ui.horizontal(|ui| {
            if glyph_button(ui, &tr(lang, "ЗАГРУЗИТЬ ШРИФТ"), 10.0, &palette, true, true).clicked()
            {
                install = true;
            }
            if glyph_button(ui, &tr(lang, "СБРОС"), 10.0, &palette, false, true).clicked() {
                reset = true;
            }
        });
        ui.add_space(14.0);
        if user_fonts.is_empty() {
            ui.label(
                RichText::new(tr(lang, "Своих шрифтов пока нет."))
                    .size(10.0)
                    .color(palette.dim),
            );
        } else {
            for name in &user_fonts {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name.clone()).size(12.0).color(palette.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Trash, 26.0, &palette, palette.gray, None, false)
                            .clicked()
                        {
                            remove = Some(name.clone());
                        }
                    });
                });
            }
        }

        if install {
            self.add_user_font();
            ui.ctx().request_repaint();
        }
        if reset {
            self.reset_fonts();
            ui.ctx().request_repaint();
        }
        if let Some(name) = remove {
            self.remove_user_font(&name);
            ui.ctx().request_repaint();
        }
    }

    fn settings_language(&mut self, ui: &mut Ui) {
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);
        section_title(ui, &tr(lang, "ЯЗЫК ИНТЕРФЕЙСА"), &palette);
        ui.add_space(6.0);
        for option in Lang::all() {
            let active = self.lang == option;
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
            let fill = if active {
                palette.surface_high
            } else if response.hovered() {
                palette.surface
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 1.0, fill);
            ui.painter().rect_stroke(
                rect,
                1.0,
                Stroke::new(1.0_f32, if active { palette.accent } else { palette.line }),
            );
            ui.painter().text(
                egui::Pos2::new(rect.left() + 14.0, rect.center().y - 7.0),
                egui::Align2::LEFT_CENTER,
                option.label(),
                FontId::new(12.0, body.clone()),
                if active { palette.accent } else { palette.text },
            );
            ui.painter().text(
                egui::Pos2::new(rect.left() + 14.0, rect.center().y + 8.0),
                egui::Align2::LEFT_CENTER,
                option.code().to_uppercase(),
                FontId::new(9.0, display.clone()),
                palette.dim,
            );
            if active {
                let check = egui::Rect::from_center_size(
                    egui::Pos2::new(rect.right() - 20.0, rect.center().y),
                    Vec2::splat(18.0),
                );
                icon_painter(ui.painter(), check, Icon::Check, palette.accent);
            }
            if response.clicked() && !active {
                self.lang = option;
                self.prefs.language = option.code().to_string();
                self.save_prefs();
                ui.ctx().request_repaint();
            }
        }
        ui.add_space(14.0);
        ui.label(
            RichText::new(tr(
                lang,
                "Названия треков, плейлистов и имена артистов не переводятся.",
            ))
            .font(FontId::new(10.0, body))
            .color(palette.dim),
        );
    }

    fn settings_about(
        ui: &mut Ui,
        lang: Lang,
        body: &FontFamily,
        display: &FontFamily,
        palette: &Palette,
    ) {
        section_title(ui, &tr(lang, "PIXTONE · ЛИЧНЫЙ ПЛЕЕР"), palette);
        ui.add_space(6.0);
        ui.label(
            RichText::new(spaced("PIXTONE 2.1.1"))
                .font(FontId::new(22.0, display.clone()))
                .color(palette.text),
        );
        ui.label(
            RichText::new(format!("{}: 2.1.1 · DESKTOP", tr(lang, "ВЕРСИЯ")))
                .font(FontId::new(11.0, body.clone()))
                .color(palette.gray),
        );
        ui.add_space(12.0);
        ui.label(
            RichText::new(tr(
                lang,
                "Локальный музыкальный плеер. Музыка только с этого компьютера, без облака и аккаунтов.",
            ))
            .font(FontId::new(11.0, body.clone()))
            .color(palette.gray),
        );
        ui.add_space(18.0);

        // Лицензии — как в мобильной версии: разделы, строка на каждый
        // компонент и открытие полного текста по клику.
        section_title(ui, &tr(lang, "ЛИЦЕНЗИИ"), palette);
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr(
                lang,
                "Открытые лицензии и уведомления правообладателей. Нажмите на строку, чтобы прочитать текст.",
            ))
            .font(FontId::new(10.0, body.clone()))
            .color(palette.gray),
        );
        ui.add_space(14.0);

        let groups: [(&str, &[(&str, &str, &str)]); 3] = [
            (
                "ШРИФТЫ",
                &[
                    ("DOTO", "SIL OFL 1.1", "licenses/OFL-Doto.txt"),
                    (
                        "PIXELIFY SANS",
                        "SIL OFL 1.1",
                        "licenses/OFL-PixelifySans.txt",
                    ),
                    (
                        "SPACE GROTESK",
                        "SIL OFL 1.1",
                        "licenses/OFL-SpaceGrotesk.txt",
                    ),
                ],
            ),
            (
                "БИБЛИОТЕКИ",
                &[
                    ("EFRAME / EGUI", "MIT", "licenses/MIT.txt"),
                    ("RODIO · SYMPHONIA", "MIT", "licenses/MIT.txt"),
                    ("LOFTY", "MIT", "licenses/MIT.txt"),
                    ("RUSQLITE · SQLITE", "MIT", "licenses/MIT.txt"),
                    ("IMAGE", "MIT", "licenses/MIT.txt"),
                    ("UREQ · RUSTLS", "MIT", "licenses/MIT.txt"),
                    ("AB_GLYPH", "APACHE 2.0", "licenses/Apache-2.0.txt"),
                ],
            ),
            (
                "УВЕДОМЛЕНИЯ",
                &[(
                    "THIRD-PARTY NOTICES",
                    "TXT",
                    "licenses/THIRD_PARTY_NOTICES.txt",
                )],
            ),
        ];
        for (title, entries) in groups {
            section_title(ui, &tr(lang, title), palette);
            ui.add_space(4.0);
            for (index, (name, license, asset)) in entries.iter().enumerate() {
                if index > 0 {
                    ui.add_space(5.0);
                    divider(ui, palette);
                    ui.add_space(5.0);
                }
                if license_row(ui, name, license, palette, body, display) {
                    crate::widgets::open_license(name, asset);
                }
            }
            ui.add_space(14.0);
        }
    }
}

fn settings_row(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    palette: &Palette,
    body: &FontFamily,
    display: &FontFamily,
    _lang: Lang,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 1.0, palette.surface);
    }
    ui.painter().text(
        egui::Pos2::new(rect.left() + 4.0, rect.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::new(12.0, body.clone()),
        palette.text,
    );
    ui.painter().text(
        egui::Pos2::new(rect.left() + 4.0, rect.center().y + 8.0),
        egui::Align2::LEFT_CENTER,
        subtitle,
        FontId::new(9.0, display.clone()),
        palette.dim,
    );
    ui.painter().text(
        egui::Pos2::new(rect.right() - 10.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        "›",
        FontId::new(18.0, display.clone()),
        palette.dim,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
