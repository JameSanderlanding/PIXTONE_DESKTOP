use crate::app::{Action, FontPurpose, PixtonApp, Repeat};
use crate::data::*;
use crate::i18n::tr;
use crate::widgets::*;
use eframe::egui::{
    self, Align2, Color32, FontId, Margin, Pos2, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

fn vertical_label(ui: &mut Ui, text: &str, size: f32, family: &egui::FontFamily, color: Color32) {
    ui.label(
        RichText::new(text)
            .font(FontId::new(size, family.clone()))
            .color(color),
    );
}

/// Кнопка «T»: переключает панель текста и панель управления.
fn t_toggle_button(ui: &mut Ui, palette: &crate::theme::Palette, active: bool) -> egui::Response {
    let size = 26.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = response.hovered();
    let fill = if active {
        palette.accent
    } else if hovered {
        palette.surface_high
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 1.0, fill);
    if !active {
        ui.painter()
            .rect_stroke(rect, 1.0, Stroke::new(1.0_f32, palette.line));
    }
    let color = if active {
        palette.background
    } else if hovered {
        palette.accent
    } else {
        palette.text
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "T",
        FontId::proportional(13.0),
        color,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn preset_label(preset: crate::dsp::EqPreset) -> &'static str {
    match preset {
        crate::dsp::EqPreset::Flat => "ПЛОСКИЙ",
        crate::dsp::EqPreset::Bass => "БАС",
        crate::dsp::EqPreset::Vocal => "ВОКАЛ",
        crate::dsp::EqPreset::Rock => "РОК",
        crate::dsp::EqPreset::Custom => "СВОЙ",
    }
}

fn band_label(hz: i32) -> String {
    if hz < 1000 {
        format!("{hz} Hz")
    } else {
        format!("{:.1} kHz", hz as f32 / 1000.0)
    }
}

fn db_label(mb: i32) -> String {
    format!("{:+.1} dB", mb as f32 / 100.0)
}

impl PixtonApp {
    pub(crate) fn player_screen(&mut self, ctx: &egui::Context) {
        let palette = self.pal();
        let lang = self.lang;
        let body = self.fam(FontPurpose::Body);
        let display = self.fam(FontPurpose::Display);
        let brand = self.fam(FontPurpose::Brand);
        let mut actions: Vec<Action> = Vec::new();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(palette.background)
                    .inner_margin(Margin::symmetric(26.0, 16.0)),
            )
            .show(ctx, |ui| {
                // Верхняя строка: назад, название раздела, служебные кнопки.
                ui.horizontal(|ui| {
                    if icon_button(ui, Icon::Back, 34.0, &palette, palette.text, None, false)
                        .clicked()
                    {
                        actions.push(Action::ClosePlayer);
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(spaced(&tr(lang, "PIXTONE / ПЛЕЕР").to_uppercase()))
                            .font(FontId::new(12.0, brand.clone()))
                            .color(palette.gray),
                    );
                    // Верхний ряд иконок (полный экран, настройки, очередь,
                    // звук, закрыть) убран: экран плеера остаётся чистым,
                    // все действия доступны в нижнем ряду и на главном экране.
                });

                ui.add_space(10.0);
                let Some(track) = self.current_track().cloned() else {
                    ui.vertical_centered(|ui| {
                        ui.add_space(ui.available_height() * 0.3);
                        vertical_label(
                            ui,
                            &tr(lang, "НИЧЕГО НЕ ИГРАЕТ").to_uppercase(),
                            18.0,
                            &display,
                            palette.dim,
                        );
                        ui.add_space(10.0);
                        if glyph_button(ui, &tr(lang, "НАЗАД"), 11.0, &palette, false, true)
                            .clicked()
                        {
                            actions.push(Action::ClosePlayer);
                        }
                    });
                    return;
                };

                let playing = self.player.is_playing();
                let progress = if self.player.duration_ms > 0 {
                    self.player.position_ms() as f32 / self.player.duration_ms as f32
                } else {
                    0.0
                };
                let fraction = self.drag_position.unwrap_or(progress);
                let texture = track
                    .artwork
                    .as_deref()
                    .and_then(|path| self.texture(path))
                    .cloned();

                let wide = ui.available_width() > 860.0;

                if !wide {
                    // Узкое окно: прежняя вертикальная раскладка.
                    ui.vertical_centered(|ui| {
                        let cover_size = (ui.available_width() * 0.55).clamp(150.0, 300.0);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(cover_size), Sense::hover());
                        draw_cover(
                            ui.painter(),
                            rect,
                            texture.as_ref(),
                            &palette,
                            track.id as u64,
                        );
                        ui.add_space(12.0);
                        self.player_info_column(
                            ui,
                            &track,
                            &body,
                            &display,
                            &palette,
                            &mut actions,
                        );
                        ui.add_space(10.0);
                        let (resp, value) = progress_bar(ui, fraction, &palette, 12.0);
                        if let Some(value) = value {
                            if resp.dragged() || resp.clicked() {
                                self.drag_position = Some(value);
                            }
                        }
                        if resp.drag_stopped() || resp.clicked() {
                            if let Some(value) = self.drag_position.take().or(value) {
                                actions.push(Action::SeekFraction(value));
                            }
                        }
                    });
                } else {
                    // Широкое окно: слева обложка, справа текст или управление.
                    let area_height = ui.available_height();
                    let cover_size = (area_height * 0.78).clamp(260.0, 520.0);
                    let mut seek: Option<f32> = None;

                    ui.horizontal_top(|ui| {
                        // Обложка и подпись под ней.
                        ui.vertical(|ui| {
                            // Колонка строго по ширине обложки: длинное название
                            // не должно растягивать её и сдвигать текст справа.
                            ui.set_width(cover_size);
                            ui.set_max_width(cover_size);
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(cover_size), Sense::hover());
                            draw_cover(
                                ui.painter(),
                                rect,
                                texture.as_ref(),
                                &palette,
                                track.id as u64,
                            );
                            ui.add_space(14.0);
                            // Название: если не влезает — бегущая строка,
                            // как в мини-плеере на главном экране.
                            let title_rect = ui
                                .allocate_exact_size(
                                    Vec2::new(cover_size, 32.0),
                                    Sense::hover(),
                                )
                                .0;
                            let title = track.effective_title();
                            let title_font = FontId::new(26.0, display.clone());
                            let galley =
                                ui.painter()
                                    .layout_no_wrap(title.clone(), title_font, palette.text);
                            let overflow = (galley.size().x - title_rect.width()).max(0.0);
                            let mut offset = 0.0;
                            if overflow > 1.0 {
                                let now = ui.ctx().input(|i| i.time);
                                let key = format!("player-title|{title}|{:.0}", cover_size);
                                if self.marquee_key != key {
                                    self.marquee_key = key;
                                    self.marquee_t0 = now;
                                }
                                let elapsed = (now - self.marquee_t0).max(0.0) as f32;
                                let speed = 45.0_f32;
                                let pause = 1.2_f32;
                                let dur = overflow / speed;
                                let cycle = 2.0 * (pause + dur);
                                let phase = elapsed % cycle;
                                offset = if phase < pause {
                                    0.0
                                } else if phase < pause + dur {
                                    (phase - pause) * speed
                                } else if phase < 2.0 * pause + dur {
                                    overflow
                                } else {
                                    overflow - (phase - (2.0 * pause + dur)) * speed
                                };
                                ui.ctx().request_repaint();
                            }
                            ui.painter().with_clip_rect(title_rect).galley(
                                Pos2::new(title_rect.left() - offset, title_rect.top()),
                                galley,
                                palette.text,
                            );
                            let artist = track.effective_artist();
                            ui.add(
                                egui::Label::new(
                                    RichText::new(if artist.is_empty() {
                                        tr(lang, "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ").to_string()
                                    } else {
                                        artist
                                    })
                                    .font(FontId::new(13.0, body.clone()))
                                    .color(palette.gray),
                                )
                                .truncate(),
                            );
                            if !track.album.trim().is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(spaced(&track.album.to_uppercase()))
                                            .size(9.0)
                                            .color(palette.dim),
                                    )
                                    .truncate(),
                                );
                            }
                        });

                        ui.add_space(26.0);

                        ui.vertical(|ui| {
                            let width = ui.available_width().max(240.0);
                            ui.set_width(width);

                            if !self.player_text_panel {
                                // Режим управления (кнопка «T»).
                                self.player_controls_block(
                                    ui,
                                    &track,
                                    &palette,
                                    &body,
                                    &display,
                                    fraction,
                                    playing,
                                    area_height,
                                    &mut seek,
                                    &mut actions,
                                );
                            } else {
                                // Режим текста: текст сверху, под ним управление.
                                let controls_height = 150.0;
                                let text_height = (area_height - controls_height).max(120.0);
                                self.player_lyrics_block(
                                    ui,
                                    text_height,
                                    &palette,
                                    &body,
                                    &display,
                                );
                                ui.add_space(6.0);
                                self.player_transport_row(
                                    ui,
                                    &palette,
                                    fraction,
                                    playing,
                                    &mut seek,
                                    &mut actions,
                                );
                            }
                        });
                    });

                    if let Some(value) = seek {
                        actions.push(Action::SeekFraction(value));
                    }
                }

                let _ = &brand;
            });

        let ctx_clone = ctx.clone();
        for action in actions {
            self.apply_action(&ctx_clone, action);
        }
    }

    /// Текст песни в панели плеера: прокрутка, подсветка текущей строки.
    fn player_lyrics_block(
        &mut self,
        ui: &mut Ui,
        height: f32,
        palette: &crate::theme::Palette,
        body: &egui::FontFamily,
        display: &egui::FontFamily,
    ) {
        let lang = self.lang;
        let Some(track_id) = self.now_playing else {
            return;
        };
        // Если текст не загружен для этого трека — подгружаем.
        if self.lyrics_track != Some(track_id) {
            self.load_lyrics_for_player(track_id);
        }
        let position = self.player.position_ms();
        let lyrics = self.lyrics.clone();
        let loading = self.lyrics_loading;
        let error = self.lyrics_error.clone();

        let frame = egui::Frame::none()
            .fill(palette.surface)
            .stroke(Stroke::new(1.0_f32, palette.line))
            .inner_margin(Margin::symmetric(14.0, 12.0));
        frame.show(ui, |ui| {
            ui.set_height(height);
            ui.set_min_height(height);
            let Some(lyrics) = lyrics else {
                ui.vertical_centered(|ui| {
                    ui.add_space(height * 0.35);
                    if loading {
                        let time = ui.ctx().input(|i| i.time) as f32;
                        let dots = ((time * 2.0) as usize % 3) + 1;
                        ui.label(
                            RichText::new("•".repeat(dots))
                                .size(20.0)
                                .color(palette.accent),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr(lang, "Ищем текст в интернете."))
                                .size(10.0)
                                .color(palette.dim),
                        );
                        ui.ctx()
                            .request_repaint_after(std::time::Duration::from_millis(200));
                    } else {
                        ui.label(
                            RichText::new(tr(lang, "ТЕКСТ НЕ НАЙДЕН"))
                                .font(FontId::new(13.0, display.clone()))
                                .color(palette.gray),
                        );
                        if let Some(error) = error {
                            ui.add_space(4.0);
                            ui.label(RichText::new(error).size(9.0).color(palette.dim));
                        }
                    }
                });
                return;
            };

            if lyrics.lines.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(height * 0.35);
                    ui.label(
                        RichText::new(tr(lang, "ТЕКСТ НЕ НАЙДЕН"))
                            .font(FontId::new(13.0, display.clone()))
                            .color(palette.gray),
                    );
                });
                return;
            }

            // Активная строка по времени.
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
                .player_lyrics_manual_at
                .map(|at| at.elapsed())
                .unwrap_or_default();
            const FOLLOW_RESUME_IDLE: std::time::Duration = std::time::Duration::from_secs(10);
            let follow = self.player_lyrics_follow || idle_for >= FOLLOW_RESUME_IDLE;
            let previous_offset = self.player_lyrics_manual_offset;
            let previous_active = self.player_lyrics_prev_active;
            let mut scroll_top = 0.0f32;
            let mut active_top: Option<f32> = None;
            let mut active_bottom: Option<f32> = None;
            let scroll = ScrollArea::vertical()
                // id включает трек: открытие текста другой песни начинается сверху.
                .id_salt(("player_lyrics_scroll", self.now_playing))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    scroll_top = ui.min_rect().top();
                    for (index, line) in lyrics.lines.iter().enumerate() {
                        let active = active_index == Some(index);
                        let text = if line.text.trim().is_empty() {
                            "♪".to_string()
                        } else {
                            line.text.clone()
                        };
                        let color = if active {
                            palette.accent
                        } else if lyrics.synced {
                            palette.gray
                        } else {
                            palette.text
                        };
                        let response = ui.add(
                            egui::Label::new(
                                RichText::new(text)
                                    .font(FontId::new(13.0, body.clone()))
                                    .color(color),
                            )
                            .wrap()
                            .sense(Sense::click()),
                        );
                        if response.clicked() && line.time_ms >= 0 {
                            self.player.seek_ms(line.time_ms);
                        }
                        if active {
                            // Границы активной строки в координатах контента.
                            active_top = Some(response.rect.top() - scroll_top);
                            active_bottom = Some(response.rect.bottom() - scroll_top);
                            if follow {
                                ui.scroll_to_rect(response.rect, Some(egui::Align::Center));
                            }
                        }
                        ui.add_space(3.0);
                    }
                });
            // Реагируем на ручную прокрутку пользователя.
            let new_offset = scroll.state.offset.y;
            let viewport_height = scroll.inner_rect.height();
            let user_scrolled = (new_offset - previous_offset).abs() > 0.5
                && ui.input(|i| {
                    i.raw_scroll_delta.y.abs() > 0.0 || i.pointer.is_decidedly_dragging()
                });
            if user_scrolled {
                self.player_lyrics_follow = false;
                self.player_lyrics_manual_at = Some(std::time::Instant::now());
                self.player_lyrics_manual_offset = new_offset;
            } else if self.player_lyrics_follow {
                self.player_lyrics_manual_offset = new_offset;
            }
            // Активная строка дошла до места, где остановился пользователь, —
            // снова следуем за ней, не дожидаясь 10 секунд.
            let active_changed = previous_active != active_index;
            let follow_after_idle = self
                .player_lyrics_manual_at
                .map(|at| at.elapsed() >= FOLLOW_RESUME_IDLE)
                .unwrap_or(false);
            let reached_user = active_changed
                && active_bottom
                    .map(|bottom| bottom >= self.player_lyrics_manual_offset)
                    .unwrap_or(false)
                && active_top
                    .map(|top| top <= self.player_lyrics_manual_offset + viewport_height)
                    .unwrap_or(false);
            if !self.player_lyrics_follow && (follow_after_idle || reached_user) {
                self.player_lyrics_follow = true;
                self.player_lyrics_manual_at = None;
            }
            self.player_lyrics_prev_active = active_index;
            // Пока ждём возврата автопрокрутки, окно должно просыпаться само.
            if !self.player_lyrics_follow && self.player_lyrics_manual_at.is_some() {
                let left = FOLLOW_RESUME_IDLE.saturating_sub(idle_for);
                ui.ctx()
                    .request_repaint_after(left.max(std::time::Duration::from_millis(100)));
            }
        });
    }

    /// Ряд перемотки + кнопки транспорта (повтор, назад, плей, вперёд).
    fn player_transport_row(
        &mut self,
        ui: &mut Ui,
        palette: &crate::theme::Palette,
        fraction: f32,
        playing: bool,
        seek: &mut Option<f32>,
        actions: &mut Vec<Action>,
    ) {
        let display = self.fam(FontPurpose::Display);
        let (resp, value) = progress_bar(ui, fraction, palette, 12.0);
        if resp.dragged() || resp.clicked() {
            if let Some(value) = value {
                self.drag_position = Some(value);
            }
        }
        if resp.drag_stopped() || resp.clicked() {
            if let Some(value) = self.drag_position.take().or(value) {
                *seek = Some(value);
            }
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} / {}",
                    format_duration(self.player.position_ms()),
                    format_duration(self.player.duration_ms)
                ))
                .font(FontId::new(10.0, display.clone()))
                .color(palette.dim),
            );
        });
        ui.add_space(2.0);
        // Ряд кнопок центрируется ровно по полосе прогресса. Ширину ряда
        // нельзя вычислить заранее (внутри есть ползунок громкости), поэтому
        // берём фактическую из прошлого кадра и запоминаем новую.
        let row_width = if self.player_row_width > 0.5 {
            self.player_row_width
        } else {
            0.0
        };
        let padding = ((ui.available_width() - row_width) * 0.5).max(0.0);
        ui.horizontal(|ui| {
            if row_width > 0.5 {
                ui.add_space(padding);
            }
            let row_begin = ui.cursor().left();
            {
                if icon_button(
                    ui,
                    Icon::Shuffle,
                    32.0,
                    palette,
                    if self.queue.shuffle {
                        palette.accent
                    } else {
                        palette.gray
                    },
                    None,
                    self.queue.shuffle,
                )
                .clicked()
                {
                    self.toggle_shuffle();
                }
                ui.add_space(8.0);
                let repeat_icon = if self.queue.repeat == Repeat::One {
                    Icon::RepeatOne
                } else {
                    Icon::Repeat
                };
                if icon_button(
                    ui,
                    repeat_icon,
                    32.0,
                    palette,
                    if self.queue.repeat == Repeat::Off {
                        palette.gray
                    } else {
                        palette.accent
                    },
                    None,
                    self.queue.repeat != Repeat::Off,
                )
                .clicked()
                {
                    self.cycle_repeat();
                }
                ui.add_space(8.0);
                if icon_button(ui, Icon::Previous, 36.0, palette, palette.text, None, false)
                    .clicked()
                {
                    self.previous_track();
                }
                if icon_button(
                    ui,
                    if playing { Icon::Pause } else { Icon::Play },
                    46.0,
                    palette,
                    palette.background,
                    Some(palette.accent),
                    false,
                )
                .clicked()
                {
                    self.toggle_play();
                }
                if icon_button(ui, Icon::Next, 36.0, palette, palette.text, None, false).clicked() {
                    self.advance_track(false);
                }
                ui.add_space(8.0);
                if let Some(id) = self.now_playing {
                    let favorite = self
                        .current_track()
                        .map(|track| track.favorite)
                        .unwrap_or(false);
                    if icon_button(
                        ui,
                        Icon::Heart,
                        30.0,
                        palette,
                        if favorite {
                            palette.accent
                        } else {
                            palette.gray
                        },
                        None,
                        favorite,
                    )
                    .clicked()
                    {
                        actions.push(Action::ToggleFavorite(id));
                    }
                }
                ui.add_space(8.0);
                // Кнопка «T» сразу за сердечком, затем эквалайзер, справа — громкость.
                let toggle = t_toggle_button(ui, palette, self.player_text_panel);
                if toggle.clicked() {
                    self.player_text_panel = !self.player_text_panel;
                }
                ui.add_space(6.0);
                if icon_button(
                    ui,
                    Icon::Note,
                    28.0,
                    palette,
                    if self.show_sound {
                        palette.accent
                    } else {
                        palette.gray
                    },
                    None,
                    self.show_sound,
                )
                .clicked()
                {
                    actions.push(Action::ToggleSound);
                }
                ui.add_space(8.0);
                self.volume_control(ui, palette, 100.0);
            }
            let row_end = ui.cursor().left();
            if row_end > row_begin {
                self.player_row_width = row_end - row_begin;
            }
        });
        let _ = actions;
    }

    /// Иконка mute + ползунок громкости.
    fn volume_control(&mut self, ui: &mut Ui, palette: &crate::theme::Palette, width: f32) {
        let volume = self.player.volume;
        if icon_button(
            ui,
            if volume <= 0.01 {
                Icon::Mute
            } else {
                Icon::Volume
            },
            26.0,
            palette,
            palette.gray,
            None,
            false,
        )
        .clicked()
        {
            if volume <= 0.01 {
                self.player.set_volume(self.prefs.volume.max(0.5));
            } else {
                self.prefs.volume = volume;
                self.player.set_volume(0.0);
            }
        }
        let (_, value) = volume_bar(ui, volume, palette, width);
        if let Some(value) = value {
            self.player.set_volume(value);
            self.prefs.volume = value;
            self.save_prefs();
        }
    }

    /// Блок управления на всю высоту панели (режим кнопки «T»).
    fn player_controls_block(
        &mut self,
        ui: &mut Ui,
        track: &Track,
        palette: &crate::theme::Palette,
        body: &egui::FontFamily,
        display: &egui::FontFamily,
        fraction: f32,
        playing: bool,
        area_height: f32,
        seek: &mut Option<f32>,
        actions: &mut Vec<Action>,
    ) {
        let lang = self.lang;
        self.player_info_column(ui, track, body, display, palette, actions);
        ui.add_space(22.0);

        let (resp, value) = progress_bar(ui, fraction, palette, 12.0);
        if resp.dragged() || resp.clicked() {
            if let Some(value) = value {
                self.drag_position = Some(value);
            }
        }
        if resp.drag_stopped() || resp.clicked() {
            if let Some(value) = self.drag_position.take().or(value) {
                *seek = Some(value);
            }
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} / {}",
                    format_duration(self.player.position_ms()),
                    format_duration(self.player.duration_ms)
                ))
                .font(FontId::new(11.0, display.clone()))
                .color(palette.dim),
            );
        });
        ui.add_space(14.0);

        // Ряд кнопок тоже центрируется по полосе прогресса — тем же
        // измерением фактической ширины, что и в режиме текста.
        let row_width = self.player_controls_row_width.max(0.0);
        let padding = ((ui.available_width() - row_width) * 0.5).max(0.0);
        ui.horizontal(|ui| {
            if row_width > 0.5 {
                ui.add_space(padding);
            }
            let row_begin = ui.cursor().left();
            {
                if icon_button(
                    ui,
                    Icon::Shuffle,
                    36.0,
                    palette,
                    if self.queue.shuffle {
                        palette.accent
                    } else {
                        palette.gray
                    },
                    None,
                    self.queue.shuffle,
                )
                .clicked()
                {
                    self.toggle_shuffle();
                }
                ui.add_space(6.0);
                if icon_button(ui, Icon::Previous, 42.0, palette, palette.text, None, false)
                    .clicked()
                {
                    self.previous_track();
                }
                if icon_button(
                    ui,
                    if playing { Icon::Pause } else { Icon::Play },
                    54.0,
                    palette,
                    palette.background,
                    Some(palette.accent),
                    false,
                )
                .clicked()
                {
                    self.toggle_play();
                }
                if icon_button(ui, Icon::Next, 42.0, palette, palette.text, None, false).clicked() {
                    self.advance_track(false);
                }
                ui.add_space(6.0);
                let repeat_icon = if self.queue.repeat == Repeat::One {
                    Icon::RepeatOne
                } else {
                    Icon::Repeat
                };
                if icon_button(
                    ui,
                    repeat_icon,
                    36.0,
                    palette,
                    if self.queue.repeat == Repeat::Off {
                        palette.gray
                    } else {
                        palette.accent
                    },
                    None,
                    self.queue.repeat != Repeat::Off,
                )
                .clicked()
                {
                    self.cycle_repeat();
                }
                ui.add_space(6.0);
                // «T» за сердечком, справа — громкость (как в режиме текста).
                if let Some(id) = self.now_playing {
                    let favorite = self
                        .current_track()
                        .map(|track| track.favorite)
                        .unwrap_or(false);
                    if icon_button(
                        ui,
                        Icon::Heart,
                        32.0,
                        palette,
                        if favorite {
                            palette.accent
                        } else {
                            palette.gray
                        },
                        None,
                        favorite,
                    )
                    .clicked()
                    {
                        actions.push(Action::ToggleFavorite(id));
                    }
                }
                ui.add_space(6.0);
                let toggle = t_toggle_button(ui, palette, false);
                if toggle.clicked() {
                    self.player_text_panel = true;
                }
                ui.add_space(6.0);
                // Эквалайзер между «T» и громкостью — как в режиме текста.
                if icon_button(
                    ui,
                    Icon::Note,
                    30.0,
                    palette,
                    if self.show_sound {
                        palette.accent
                    } else {
                        palette.gray
                    },
                    None,
                    self.show_sound,
                )
                .clicked()
                {
                    actions.push(Action::ToggleSound);
                }
                ui.add_space(6.0);
                self.volume_control(ui, palette, 120.0);
            }
            let row_end = ui.cursor().left();
            if row_end > row_begin {
                self.player_controls_row_width = row_end - row_begin;
            }
        });
        let _ = (area_height, lang);
    }

    fn player_info_column(
        &mut self,
        ui: &mut Ui,
        track: &Track,
        body: &egui::FontFamily,
        display: &egui::FontFamily,
        palette: &crate::theme::Palette,
        actions: &mut Vec<Action>,
    ) {
        let lang = self.lang;
        ui.label(
            RichText::new(track.effective_title())
                .font(FontId::new(32.0, display.clone()))
                .color(palette.text),
        );
        let artist = track.effective_artist();
        ui.label(
            RichText::new(if artist.is_empty() {
                tr(lang, "НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ").to_string()
            } else {
                artist
            })
            .font(FontId::new(14.0, body.clone()))
            .color(palette.gray),
        );
        if !track.album.trim().is_empty() {
            ui.label(
                RichText::new(spaced(&track.album.to_uppercase()))
                    .size(9.0)
                    .color(palette.dim),
            );
        }
        // Дополнительный ряд кнопок (избранное / текст / звук / поделиться /
        // изменить) убран: всё это доступно в нижнем ряду управления.
        let _ = (body, actions);
    }

    pub(crate) fn sound_window(&mut self, ctx: &egui::Context) {
        if !self.show_sound {
            return;
        }
        let palette = self.pal();
        let lang = self.lang;
        let display = self.fam(FontPurpose::Display);
        let mut open = true;
        egui::Window::new(tr(lang, "ЗВУК").to_uppercase())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                section_title(ui, &tr(lang, "СКОРОСТЬ"), &palette);
                let mut speed = self.player.speed;
                if ui
                    .add(
                        egui::Slider::new(&mut speed, 0.5..=1.5)
                            .step_by(0.05)
                            .fixed_decimals(2),
                    )
                    .changed()
                {
                    self.player.set_speed(speed);
                    self.prefs.fx_speed = speed;
                    self.save_prefs();
                }
                ui.label(
                    RichText::new(format!("{:.2}×", speed))
                        .size(10.0)
                        .color(palette.dim),
                );
                ui.add_space(8.0);
                section_title(ui, &tr(lang, "РЕВЕРБ"), &palette);
                let mut reverb_enabled = self.player.reverb_enabled;
                if ui
                    .checkbox(
                        &mut reverb_enabled,
                        RichText::new(tr(lang, "ВКЛЮЧИТЬ")).size(11.0),
                    )
                    .changed()
                {
                    self.player.set_reverb(
                        reverb_enabled,
                        self.player.reverb_room,
                        self.player.reverb_damp,
                        self.player.reverb_wet,
                    );
                    self.prefs.fx_reverb_enabled = reverb_enabled;
                    self.save_prefs();
                }
                if reverb_enabled {
                    for (title, value, min, max) in [
                        ("РАЗМЕР", self.player.reverb_room, 0, 100),
                        ("ЗАТУХАНИЕ", self.player.reverb_damp, 0, 100),
                        ("УРОВЕНЬ", self.player.reverb_wet, 0, 100),
                    ] {
                        let mut current = value as f32;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr(lang, title))
                                    .size(10.0)
                                    .color(palette.gray),
                            );
                            let changed = ui
                                .add(
                                    egui::Slider::new(&mut current, min as f32..=max as f32)
                                        .show_value(false),
                                )
                                .changed();
                            ui.label(
                                RichText::new(format!("{}%", current as i32))
                                    .size(10.0)
                                    .color(palette.dim),
                            );
                            if changed {
                                let room = if title == "РАЗМЕР" {
                                    current as i32
                                } else {
                                    self.player.reverb_room
                                };
                                let damp = if title == "ЗАТУХАНИЕ" {
                                    current as i32
                                } else {
                                    self.player.reverb_damp
                                };
                                let wet = if title == "УРОВЕНЬ" {
                                    current as i32
                                } else {
                                    self.player.reverb_wet
                                };
                                self.player.set_reverb(true, room, damp, wet);
                                self.prefs.fx_reverb_room = room;
                                self.prefs.fx_reverb_damp = damp;
                                self.prefs.fx_reverb_wet = wet;
                                self.save_prefs();
                            }
                        });
                    }
                }
                ui.add_space(8.0);
                section_title(ui, &tr(lang, "БАС"), &palette);
                let mut bass_enabled = self.player.bass_enabled;
                if ui
                    .checkbox(
                        &mut bass_enabled,
                        RichText::new(tr(lang, "ВКЛЮЧИТЬ")).size(11.0),
                    )
                    .changed()
                {
                    self.player
                        .set_bass(bass_enabled, self.player.bass_strength);
                    self.prefs.fx_bass_enabled = bass_enabled;
                    self.save_prefs();
                }
                if bass_enabled {
                    let mut strength = self.player.bass_strength as f32;
                    if ui
                        .add(
                            egui::Slider::new(&mut strength, 0.0..=1000.0)
                                .text("СИЛА")
                                .show_value(false),
                        )
                        .changed()
                    {
                        self.player.set_bass(true, strength as i32);
                        self.prefs.fx_bass_strength = strength as i32;
                        self.save_prefs();
                    }
                    ui.label(
                        RichText::new(format!("{}%", (strength / 10.0).round() as i32))
                            .size(10.0)
                            .color(palette.dim),
                    );
                }
                ui.add_space(8.0);
                section_title(ui, &tr(lang, "ЭКВАЛАЙЗЕР"), &palette);
                ui.add_space(4.0);
                {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for preset in crate::dsp::EqPreset::all() {
                            let active = self.player.eq_preset == preset;
                            if glyph_button(
                                ui,
                                &tr(lang, preset_label(preset)),
                                9.0,
                                &palette,
                                active,
                                true,
                            )
                            .clicked()
                            {
                                self.player.set_eq_preset(preset);
                                self.prefs.fx_eq_preset = preset.code().to_string();
                                if preset != crate::dsp::EqPreset::Custom {
                                    self.player.eq_bands = self.player.eq_gains();
                                    self.prefs.fx_eq_bands = self.player.eq_bands.clone();
                                }
                                self.save_prefs();
                            }
                        }
                    });
                    ui.add_space(8.0);
                    let gains = self.player.eq_gains();
                    for (index, center) in crate::dsp::BAND_CENTERS.iter().enumerate() {
                        let mut level = gains.get(index).copied().unwrap_or(0) as f32;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(band_label(*center))
                                    .size(10.0)
                                    .color(palette.gray),
                            );
                            let changed = ui
                                .add(
                                    egui::Slider::new(
                                        &mut level,
                                        crate::dsp::MIN_MB as f32..=crate::dsp::MAX_MB as f32,
                                    )
                                    .show_value(false),
                                )
                                .changed();
                            ui.label(
                                RichText::new(db_label(level as i32))
                                    .size(10.0)
                                    .color(palette.dim),
                            );
                            if changed {
                                self.player.set_eq_band(index, level as i32);
                                self.prefs.fx_eq_preset = self.player.eq_preset.code().to_string();
                                self.prefs.fx_eq_bands = self.player.eq_bands.clone();
                                self.save_prefs();
                            }
                        });
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "При изменении скорости пресеты подстраиваются под неё.",
                        ))
                        .size(9.0)
                        .color(palette.dim),
                    );
                }
                ui.add_space(12.0);
                if glyph_button_full(
                    ui,
                    &tr(lang, "СБРОСИТЬ НАСТРОЙКИ"),
                    10.0,
                    &palette,
                    false,
                    true,
                )
                .clicked()
                {
                    // Громкость намеренно не трогаем — сбрасываются только эффекты.
                    self.player.set_speed(1.0);
                    self.prefs.fx_speed = 1.0;
                    self.player.set_eq_preset(crate::dsp::EqPreset::Flat);
                    self.prefs.fx_eq_preset = "FLAT".into();
                    self.player.eq_bands = vec![0; crate::dsp::BAND_CENTERS.len()];
                    self.prefs.fx_eq_bands = self.player.eq_bands.clone();
                    self.player.set_bass(false, 300);
                    self.prefs.fx_bass_enabled = false;
                    self.prefs.fx_bass_strength = 300;
                    self.player.set_reverb(false, 70, 40, 30);
                    self.prefs.fx_reverb_enabled = false;
                    self.prefs.fx_reverb_room = 70;
                    self.prefs.fx_reverb_damp = 40;
                    self.prefs.fx_reverb_wet = 30;
                    self.save_prefs();
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{} · PIXTONE DESKTOP", tr(lang, "СКОРОСТЬ")))
                        .font(FontId::new(9.0, display.clone()))
                        .color(palette.dim),
                );
            });
        if !open {
            self.show_sound = false;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_sound = false;
        }
    }
}
