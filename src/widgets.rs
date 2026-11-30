use crate::theme::Palette;
use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, TextureHandle, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Previous,
    Next,
    Heart,
    More,
    Settings,
    Search,
    Folder,
    Scan,
    Close,
    Shuffle,
    Repeat,
    RepeatOne,
    Back,
    List,
    Volume,
    Mute,
    Plus,
    PlusCircle,
    Image,
    Edit,
    Trash,
    Check,
    Share,
    Note,
    Text,
    ChevronDown,
    Expand,
    Queue,
    Fullscreen,
}

pub fn icon_painter(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let center = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((r * 0.16).clamp(1.0, 2.2), color);
    let filled = |points: Vec<Pos2>| {
        painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    };
    match icon {
        Icon::Play => filled(vec![
            center + Vec2::new(-r * 0.45, -r * 0.62),
            center + Vec2::new(-r * 0.45, r * 0.62),
            center + Vec2::new(r * 0.62, 0.0),
        ]),
        Icon::Pause => {
            let w = r * 0.24;
            let h = r * 0.62;
            painter.rect_filled(
                Rect::from_center_size(center + Vec2::new(-r * 0.24, 0.0), Vec2::new(w, h)),
                0.0,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(center + Vec2::new(r * 0.24, 0.0), Vec2::new(w, h)),
                0.0,
                color,
            );
        }
        Icon::Previous => {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(center.x - r * 0.62, center.y - r * 0.55),
                    Pos2::new(center.x - r * 0.44, center.y + r * 0.55),
                ),
                0.0,
                color,
            );
            filled(vec![
                center + Vec2::new(r * 0.52, -r * 0.55),
                center + Vec2::new(r * 0.52, r * 0.55),
                center + Vec2::new(-r * 0.40, 0.0),
            ]);
        }
        Icon::Next => {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(center.x + r * 0.44, center.y - r * 0.55),
                    Pos2::new(center.x + r * 0.62, center.y + r * 0.55),
                ),
                0.0,
                color,
            );
            filled(vec![
                center + Vec2::new(-r * 0.52, -r * 0.55),
                center + Vec2::new(-r * 0.52, r * 0.55),
                center + Vec2::new(r * 0.40, 0.0),
            ]);
        }
        Icon::Heart => {
            painter.circle_filled(center + Vec2::new(-r * 0.33, -r * 0.18), r * 0.40, color);
            painter.circle_filled(center + Vec2::new(r * 0.33, -r * 0.18), r * 0.40, color);
            filled(vec![
                center + Vec2::new(-r * 0.72, -r * 0.02),
                center + Vec2::new(r * 0.72, -r * 0.02),
                center + Vec2::new(0.0, r * 0.72),
            ]);
        }
        Icon::More => {
            for dx in [-r * 0.5, 0.0, r * 0.5] {
                painter.circle_filled(center + Vec2::new(dx, 0.0), r * 0.10, color);
            }
        }
        Icon::Settings => {
            for (i, dy) in [-r * 0.45, 0.0, r * 0.45].iter().enumerate() {
                painter.line_segment(
                    [
                        center + Vec2::new(-r * 0.62, *dy),
                        center + Vec2::new(r * 0.62, *dy),
                    ],
                    Stroke::new(1.4_f32, color),
                );
                let x = match i {
                    0 => -r * 0.2,
                    1 => r * 0.35,
                    _ => -r * 0.42,
                };
                painter.circle_filled(center + Vec2::new(x, *dy), r * 0.16, color);
            }
        }
        Icon::Search => {
            painter.circle_stroke(
                center + Vec2::new(-r * 0.12, -r * 0.12),
                r * 0.48,
                Stroke::new(1.8_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(r * 0.24, r * 0.24),
                    center + Vec2::new(r * 0.62, r * 0.62),
                ],
                Stroke::new(1.8_f32, color),
            );
        }
        Icon::Folder => {
            let rect = Rect::from_center_size(center, Vec2::new(r * 1.35, r * 1.0));
            painter.rect_stroke(rect, 1.0, Stroke::new(1.6_f32, color));
            painter.line_segment(
                [
                    Pos2::new(rect.left() + r * 0.06, rect.top() - r * 0.20),
                    Pos2::new(rect.left() + r * 0.48, rect.top() - r * 0.20),
                ],
                Stroke::new(1.6_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left() + r * 0.48, rect.top() - r * 0.20),
                    Pos2::new(rect.left() + r * 0.62, rect.top()),
                ],
                Stroke::new(1.6_f32, color),
            );
        }
        Icon::Image => {
            let rect = Rect::from_center_size(center, Vec2::new(r * 1.35, r * 1.05));
            painter.rect_stroke(rect, 1.0, Stroke::new(1.6_f32, color));
            painter.circle_stroke(
                Pos2::new(rect.left() + r * 0.38, rect.top() + r * 0.34),
                r * 0.14,
                Stroke::new(1.4_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left() + r * 0.14, rect.bottom() - r * 0.22),
                    Pos2::new(rect.left() + r * 0.62, rect.center().y),
                ],
                Stroke::new(1.4_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left() + r * 0.62, rect.center().y),
                    Pos2::new(rect.right() - r * 0.12, rect.bottom() - r * 0.22),
                ],
                Stroke::new(1.4_f32, color),
            );
        }
        Icon::Scan => {
            painter.circle_stroke(center, r * 0.55, Stroke::new(1.7_f32, color));
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -r * 0.25),
                    center + Vec2::new(0.0, r * 0.25),
                ],
                Stroke::new(1.7_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.25, 0.0),
                    center + Vec2::new(r * 0.25, 0.0),
                ],
                Stroke::new(1.7_f32, color),
            );
            for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                painter.line_segment(
                    [
                        center + Vec2::new(dx * r * 0.70, dy * r * 0.70),
                        center + Vec2::new(dx * r * 0.92, dy * r * 0.92),
                    ],
                    Stroke::new(1.5_f32, color),
                );
            }
        }
        Icon::Close => {
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.5, -r * 0.5),
                    center + Vec2::new(r * 0.5, r * 0.5),
                ],
                Stroke::new(1.8_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(r * 0.5, -r * 0.5),
                    center + Vec2::new(-r * 0.5, r * 0.5),
                ],
                Stroke::new(1.8_f32, color),
            );
        }
        Icon::Shuffle => {
            // Мобильная иконка Glyph.Shuffle: две пересекающиеся линии
            // и две стрелки справа (обе смотрят вправо).
            // Координаты из мобильной версии (24×24), центр (12,12).
            let pt = |x: f32, y: f32| {
                Pos2::new(
                    center.x + (x - 12.0) / 12.0 * r,
                    center.y + (y - 12.0) / 12.0 * r,
                )
            };
            for (a, b) in [
                ((3.0, 7.0), (8.0, 7.0)),
                ((8.0, 7.0), (16.0, 17.0)),
                ((16.0, 17.0), (21.0, 17.0)),
                ((3.0, 17.0), (8.0, 17.0)),
                ((8.0, 17.0), (16.0, 7.0)),
                ((16.0, 7.0), (21.0, 7.0)),
            ] {
                painter.line_segment([pt(a.0, a.1), pt(b.0, b.1)], stroke);
            }
            for (base, tip) in [
                ((18.0, 4.5), (21.0, 7.0)),
                ((18.0, 9.5), (21.0, 7.0)),
                ((18.0, 14.5), (21.0, 17.0)),
                ((18.0, 19.5), (21.0, 17.0)),
            ] {
                painter.line_segment([pt(base.0, base.1), pt(tip.0, tip.1)], stroke);
            }
        }
        Icon::Repeat | Icon::RepeatOne => {
            // Мобильная иконка Glyph.Repeat: незамкнутая дуга (290°) и
            // стрелка-шеврон сверху справа. Центр и радиус — из мобильной версии.
            let cx = center.x + (12.0 - 12.0) / 12.0 * r;
            let cy = center.y + (12.0 - 12.0) / 12.0 * r;
            let radius = 7.5 / 12.0 * r;
            // Дуга от -55° на 290° (в экранных координатах Y растёт вниз).
            let start = (-55.0_f32).to_radians();
            let sweep = 290.0_f32.to_radians();
            let steps = 28;
            let mut prev = Pos2::new(
                cx + radius * start.cos(),
                cy + radius * start.sin(),
            );
            for i in 1..=steps {
                let angle = start + sweep * (i as f32 / steps as f32);
                let point = Pos2::new(cx + radius * angle.cos(), cy + radius * angle.sin());
                painter.line_segment([prev, point], stroke);
                prev = point;
            }
            // Стрелка-шеврон: (16, 2.5) → (20.5, 5.5) → (16, 8.5)
            let pt = |x: f32, y: f32| {
                Pos2::new(
                    center.x + (x - 12.0) / 12.0 * r,
                    center.y + (y - 12.0) / 12.0 * r,
                )
            };
            painter.line_segment([pt(16.0, 2.5), pt(20.5, 5.5)], stroke);
            painter.line_segment([pt(20.5, 5.5), pt(16.0, 8.5)], stroke);
            if icon == Icon::RepeatOne {
                // Маленькая «1» внутри дуги: вертикаль и засечка.
                painter.line_segment([pt(12.0, 9.5), pt(12.0, 15.0)], stroke);
                painter.line_segment([pt(10.3, 11.0), pt(12.0, 9.5)], stroke);
            }
        }
        Icon::Back => {
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.35, 0.0),
                    center + Vec2::new(r * 0.30, -r * 0.55),
                ],
                Stroke::new(2.0_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.35, 0.0),
                    center + Vec2::new(r * 0.30, r * 0.55),
                ],
                Stroke::new(2.0_f32, color),
            );
        }
        Icon::List | Icon::Queue => {
            for dy in [-r * 0.48, 0.0, r * 0.48] {
                painter.line_segment(
                    [
                        center + Vec2::new(-r * 0.50, dy),
                        center + Vec2::new(r * 0.58, dy),
                    ],
                    Stroke::new(1.7_f32, color),
                );
                painter.circle_filled(center + Vec2::new(-r * 0.66, dy), r * 0.08, color);
            }
        }
        Icon::Volume | Icon::Mute => {
            filled(vec![
                center + Vec2::new(-r * 0.65, -r * 0.22),
                center + Vec2::new(-r * 0.38, -r * 0.22),
                center + Vec2::new(-r * 0.05, -r * 0.55),
                center + Vec2::new(-r * 0.05, r * 0.55),
                center + Vec2::new(-r * 0.38, r * 0.22),
                center + Vec2::new(-r * 0.65, r * 0.22),
            ]);
            if icon == Icon::Mute {
                painter.line_segment(
                    [
                        center + Vec2::new(r * 0.18, -r * 0.28),
                        center + Vec2::new(r * 0.62, r * 0.28),
                    ],
                    Stroke::new(1.6_f32, color),
                );
                painter.line_segment(
                    [
                        center + Vec2::new(r * 0.62, -r * 0.28),
                        center + Vec2::new(r * 0.18, r * 0.28),
                    ],
                    Stroke::new(1.6_f32, color),
                );
            } else {
                for radius in [r * 0.32, r * 0.55] {
                    painter.add(egui::Shape::line(
                        (0..=12)
                            .map(|i| {
                                let angle = -0.7 + 1.4 * (i as f32 / 12.0);
                                center + Vec2::new(radius * angle.cos(), radius * angle.sin())
                            })
                            .collect(),
                        Stroke::new(1.3_f32, color),
                    ));
                }
            }
        }
        Icon::Plus => {
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -r * 0.55),
                    center + Vec2::new(0.0, r * 0.55),
                ],
                Stroke::new(1.8_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.55, 0.0),
                    center + Vec2::new(r * 0.55, 0.0),
                ],
                Stroke::new(1.8_f32, color),
            );
        }
        Icon::PlusCircle => {
            painter.circle_stroke(center, r * 0.72, Stroke::new(1.9_f32, color));
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -r * 0.34),
                    center + Vec2::new(0.0, r * 0.34),
                ],
                Stroke::new(1.9_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.34, 0.0),
                    center + Vec2::new(r * 0.34, 0.0),
                ],
                Stroke::new(1.9_f32, color),
            );
        }
        Icon::Edit => {
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.55, r * 0.55),
                    center + Vec2::new(r * 0.42, -r * 0.42),
                ],
                Stroke::new(2.0_f32, color),
            );
            filled(vec![
                center + Vec2::new(-r * 0.62, r * 0.62),
                center + Vec2::new(-r * 0.18, r * 0.50),
                center + Vec2::new(-r * 0.50, r * 0.18),
            ]);
        }
        Icon::Trash => {
            let body = Rect::from_center_size(
                center + Vec2::new(0.0, r * 0.12),
                Vec2::new(r * 0.9, r * 1.05),
            );
            painter.rect_stroke(body, 1.0, Stroke::new(1.5_f32, color));
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.62, -r * 0.42),
                    center + Vec2::new(r * 0.62, -r * 0.42),
                ],
                Stroke::new(1.6_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.20, -r * 0.42),
                    center + Vec2::new(-r * 0.20, -r * 0.60),
                ],
                Stroke::new(1.5_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(r * 0.20, -r * 0.42),
                    center + Vec2::new(r * 0.20, -r * 0.60),
                ],
                Stroke::new(1.5_f32, color),
            );
        }
        Icon::Check => {
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.55, 0.0),
                    center + Vec2::new(-r * 0.12, r * 0.45),
                ],
                Stroke::new(2.0_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.12, r * 0.45),
                    center + Vec2::new(r * 0.58, -r * 0.48),
                ],
                Stroke::new(2.0_f32, color),
            );
        }
        Icon::Share => {
            let points = [
                center + Vec2::new(r * 0.45, -r * 0.45),
                center + Vec2::new(-r * 0.45, 0.0),
                center + Vec2::new(r * 0.45, r * 0.45),
            ];
            painter.line_segment([points[1], points[0]], stroke);
            painter.line_segment([points[1], points[2]], stroke);
            for p in points {
                painter.circle_filled(p, r * 0.20, color);
            }
        }
        Icon::Note => {
            painter.circle_stroke(
                center + Vec2::new(-r * 0.28, r * 0.38),
                r * 0.22,
                Stroke::new(1.6_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.06, r * 0.38),
                    center + Vec2::new(-r * 0.06, -r * 0.55),
                ],
                Stroke::new(1.6_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.06, -r * 0.55),
                    center + Vec2::new(r * 0.52, -r * 0.42),
                ],
                Stroke::new(1.6_f32, color),
            );
        }
        Icon::Text => {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                "T",
                FontId::proportional(rect.height() * 0.9),
                color,
            );
        }
        Icon::ChevronDown => {
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.5, -r * 0.22),
                    center + Vec2::new(0.0, r * 0.30),
                ],
                Stroke::new(1.6_f32, color),
            );
            painter.line_segment(
                [
                    center + Vec2::new(0.0, r * 0.30),
                    center + Vec2::new(r * 0.5, -r * 0.22),
                ],
                Stroke::new(1.6_f32, color),
            );
        }
        Icon::Expand => {
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                painter.line_segment(
                    [
                        center + Vec2::new(sx * r * 0.60, sy * r * 0.60),
                        center + Vec2::new(sx * r * 0.22, sy * r * 0.22),
                    ],
                    Stroke::new(1.7_f32, color),
                );
                painter.line_segment(
                    [
                        center + Vec2::new(sx * r * 0.60, sy * r * 0.60),
                        center + Vec2::new(sx * r * 0.60, sy * r * 0.18),
                    ],
                    Stroke::new(1.7_f32, color),
                );
                painter.line_segment(
                    [
                        center + Vec2::new(sx * r * 0.60, sy * r * 0.60),
                        center + Vec2::new(sx * r * 0.18, sy * r * 0.60),
                    ],
                    Stroke::new(1.7_f32, color),
                );
            }
        }
        Icon::Fullscreen => {
            let rect = Rect::from_center_size(center, Vec2::splat(r * 1.25));
            painter.rect_stroke(rect, 1.0, Stroke::new(1.6_f32, color));
            painter.line_segment(
                [
                    center + Vec2::new(-r * 0.15, -r * 0.05),
                    center + Vec2::new(r * 0.1, r * 0.2),
                ],
                Stroke::new(1.6_f32, color),
            );
        }
    }
}

pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    palette: &Palette,
    tint: Color32,
    background: Option<Color32>,
    active: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let bg = if let Some(color) = background {
        Some(color)
    } else if active {
        Some(palette.surface_high)
    } else if response.hovered() {
        Some(palette.surface_high)
    } else {
        None
    };
    if let Some(fill) = bg {
        ui.painter().rect_filled(rect, 2.0, fill);
    }
    let inset = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.52));
    icon_painter(ui.painter(), inset, icon, tint);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub fn glyph_button(
    ui: &mut Ui,
    text: &str,
    size: f32,
    palette: &Palette,
    accent: bool,
    enabled: bool,
) -> Response {
    let padding = Vec2::new(16.0, 9.0);
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::proportional(size),
        if accent {
            palette.background
        } else {
            palette.text
        },
    );
    let desired = galley.size() + padding * 2.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    let hovered = response.hovered() && enabled;
    let fill = if accent {
        if hovered {
            palette.accent.linear_multiply(0.88)
        } else {
            palette.accent
        }
    } else if hovered {
        palette.surface_high
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if accent {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, palette.line)
    };
    ui.painter().rect_filled(rect, 1.0, fill);
    if !accent {
        ui.painter().rect_stroke(rect, 1.0, stroke);
    }
    let color = if !enabled {
        palette.dim
    } else if accent {
        palette.background
    } else if hovered {
        palette.accent
    } else {
        palette.text
    };
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, color);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub fn glyph_button_icon(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    size: f32,
    palette: &Palette,
    accent: bool,
    enabled: bool,
) -> Response {
    let padding = Vec2::new(12.0, 9.0);
    let icon_size = 15.0;
    let gap = 7.0;
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::proportional(size),
        if accent {
            palette.background
        } else {
            palette.text
        },
    );
    let desired = Vec2::new(
        galley.size().x + icon_size + gap + padding.x * 2.0,
        galley.size().y.max(icon_size) + padding.y * 2.0,
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    let hovered = response.hovered() && enabled;
    let fill = if accent {
        if hovered {
            palette.accent.linear_multiply(0.88)
        } else {
            palette.accent
        }
    } else if hovered {
        palette.surface_high
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 1.0, fill);
    if !accent {
        ui.painter()
            .rect_stroke(rect, 1.0, Stroke::new(1.0_f32, palette.line));
    }
    let color = if !enabled {
        palette.dim
    } else if accent {
        palette.background
    } else if hovered {
        palette.accent
    } else {
        palette.text
    };
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + padding.x + icon_size * 0.5, rect.center().y),
        Vec2::splat(icon_size),
    );
    icon_painter(ui.painter(), icon_rect, icon, color);
    ui.painter().galley(
        Pos2::new(
            icon_rect.right() + gap,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub fn micro_label(ui: &mut Ui, text: &str, color: Color32, size: f32) {
    ui.label(egui::RichText::new(text).size(size).color(color));
}

pub fn spaced(text: &str) -> String {
    let mut out = String::new();
    for (i, ch) in text.chars().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// Кнопка фиксированной ширины: чтобы «ВЫБРАТЬ» и «СОРТИРОВКА» были
/// одного размера и с одинаковым начертанием.
pub fn equal_width_button(ui: &mut Ui, text: &str, size: f32, palette: &Palette) -> Response {
    let width = 104.0;
    let height = 26.0;
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), FontId::proportional(size), palette.text);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 1.0, palette.surface_high);
    }
    ui.painter()
        .rect_stroke(rect, 1.0, Stroke::new(1.0_f32, palette.line));
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        if hovered {
            palette.accent
        } else {
            palette.text
        },
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Строка списка лицензий: имя, тип лицензии и стрелка.
/// Возвращает true, если по строке кликнули.
pub fn license_row(
    ui: &mut Ui,
    name: &str,
    license: &str,
    palette: &Palette,
    body: &egui::FontFamily,
    display: &egui::FontFamily,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 1.0, palette.surface_high);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(
        egui::Pos2::new(rect.left() + 2.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        FontId::new(11.5, body.clone()),
        palette.text,
    );
    ui.painter().text(
        egui::Pos2::new(rect.right() - 22.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        license,
        FontId::new(8.5, display.clone()),
        palette.dim,
    );
    ui.painter().text(
        egui::Pos2::new(rect.right() - 4.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        "›",
        FontId::new(15.0, display.clone()),
        palette.accent,
    );
    response.clicked()
}

/// Имя открытой лицензии и её текст — показываются в отдельном окне.
static OPEN_LICENSE: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);

/// Открывает текст лицензии. Файлы вшиты в бинарник через `include_str!`,
/// поэтому лицензии доступны на любом компьютере без папки `assets`.
pub fn open_license(name: &str, asset: &str) {
    let text = match asset {
        "licenses/Apache-2.0.txt" => include_str!("../assets/licenses/Apache-2.0.txt"),
        "licenses/MIT.txt" => include_str!("../assets/licenses/MIT.txt"),
        "licenses/OFL-Doto.txt" => include_str!("../assets/licenses/OFL-Doto.txt"),
        "licenses/OFL-PixelifySans.txt" => {
            include_str!("../assets/licenses/OFL-PixelifySans.txt")
        }
        "licenses/OFL-SpaceGrotesk.txt" => {
            include_str!("../assets/licenses/OFL-SpaceGrotesk.txt")
        }
        "licenses/THIRD_PARTY_NOTICES.txt" => {
            include_str!("../assets/licenses/THIRD_PARTY_NOTICES.txt")
        }
        _ => "Не удалось прочитать файл лицензии",
    };
    if let Ok(mut slot) = OPEN_LICENSE.lock() {
        *slot = Some((name.to_string(), text.to_string()));
    }
}

/// Показывает окно с текстом лицензии, если оно открыто.
pub fn license_window(ctx: &egui::Context, palette: &Palette, display: &egui::FontFamily) {
    // Состояние забираем, а не копируем: иначе после закрытия крестиком
    // оно осталось бы в статике и окно открывалось бы заново каждый кадр.
    let state = match OPEN_LICENSE.lock() {
        Ok(mut slot) => slot.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    };
    let Some((name, text)) = state else {
        return;
    };
    let mut open = true;
    egui::Window::new(name.to_uppercase())
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_size(Vec2::new(620.0, 520.0))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("license_text")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(&text)
                            .font(FontId::new(10.0, egui::FontFamily::Monospace))
                            .color(palette.gray),
                    );
                });
        });
    let _ = display;
    // Закрыли крестиком — состояние уже пустое, окно больше не появится.
    if open {
        if let Ok(mut slot) = OPEN_LICENSE.lock() {
            *slot = Some((name, text));
        }
    }
}

/// Кнопка на всю доступную ширину: как `glyph_button`, но растягивается
/// до края контейнера, а текст остаётся по центру.
pub fn glyph_button_full(
    ui: &mut Ui,
    text: &str,
    size: f32,
    palette: &Palette,
    accent: bool,
    enabled: bool,
) -> Response {
    let padding = Vec2::new(16.0, 9.0);
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::proportional(size),
        if accent {
            palette.background
        } else {
            palette.text
        },
    );
    let width = ui.available_width();
    let desired = Vec2::new(width, galley.size().y + padding.y * 2.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    let hovered = response.hovered() && enabled;
    let fill = if accent {
        if hovered {
            palette.accent.linear_multiply(0.88)
        } else {
            palette.accent
        }
    } else if hovered {
        palette.surface_high
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 1.0, fill);
    if !accent {
        ui.painter()
            .rect_stroke(rect, 1.0, Stroke::new(1.0_f32, palette.line));
    }
    let color = if !enabled {
        palette.dim
    } else if accent {
        palette.background
    } else if hovered {
        palette.accent
    } else {
        palette.text
    };
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, color);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Редактор цвета как в мобильной версии (`ColorPickerDialog`):
/// образец цвета, HEX-поле для ввода с клавиатуры и три ползунка R, G, B.
/// Возвращает новый цвет, если пользователь что-то изменил.
pub fn color_channels_editor(ui: &mut Ui, color: Color32, palette: &Palette) -> Option<Color32> {
    let mut rgb = [color.r(), color.g(), color.b()];
    let mut changed = false;

    // Строка «образец + HEX»: HEX можно править с клавиатуры.
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(46.0, 46.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, 2.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
        ui.painter()
            .rect_stroke(rect, 2.0, Stroke::new(1.0_f32, palette.line));
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("#").size(15.0).color(palette.gray));
                let id = ui.make_persistent_id("hex_color_field");
                // Черновик ввода живёт в памяти egui, чтобы поле не сбрасывалось
                // на каждый кадр, пока пользователь печатает.
                let mut text: String = ui.data_mut(|data| {
                    data.get_temp_mut_or_insert_with(id, || {
                        format!("{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
                    })
                    .clone()
                });
                let field = ui.add(
                    egui::TextEdit::singleline(&mut text)
                        .desired_width(90.0)
                        .char_limit(6)
                        .font(FontId::proportional(15.0))
                        .text_color(palette.text),
                );
                // Внешние изменения (ползунки) — обновляем черновик, если поле не в фокусе.
                if !field.has_focus() {
                    let actual = format!("{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                    if text != actual {
                        text = actual;
                    }
                } else {
                    let filtered: String = text
                        .chars()
                        .filter(|c| c.is_ascii_hexdigit())
                        .take(6)
                        .collect::<String>()
                        .to_uppercase();
                    if filtered != text {
                        text = filtered;
                    }
                    if text.len() == 6 {
                        let parsed = u8::from_str_radix(&text[0..2], 16)
                            .ok()
                            .zip(u8::from_str_radix(&text[2..4], 16).ok());
                        if let Some((r, g)) = parsed {
                            if let Ok(b) = u8::from_str_radix(&text[4..6], 16) {
                                rgb = [r, g, b];
                                changed = true;
                            }
                        }
                    }
                }
                ui.data_mut(|data| data.insert_temp(id, text));
            });
            ui.label(
                egui::RichText::new(format!("R {} · G {} · B {}", rgb[0], rgb[1], rgb[2]))
                    .size(9.0)
                    .color(palette.gray),
            );
        });
    });

    ui.add_space(8.0);
    // Ползунки каналов: у каждого свой цвет дорожки, как в мобильной версии.
    let channels: [(&str, Color32); 3] = [
        ("R", Color32::from_rgb(0xD8, 0x3B, 0x3B)),
        ("G", Color32::from_rgb(0x6F, 0xCF, 0x6F)),
        ("B", Color32::from_rgb(0x6F, 0x9B, 0xFF)),
    ];
    for (index, (label, track_color)) in channels.into_iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).size(9.0).color(palette.dim));
            let mut value = f32::from(rgb[index]);
            let mut slider = egui::Slider::new(&mut value, 0.0..=255.0)
                .show_value(false)
                .trailing_fill(true);
            slider = slider.handle_shape(egui::style::HandleShape::Circle);
            let response = ui.scope(|ui| {
                let visuals = &mut ui.style_mut().visuals;
                visuals.selection.bg_fill = track_color;
                visuals.widgets.inactive.bg_fill = palette.line;
                ui.add(slider)
            });
            if response.inner.changed() {
                rgb[index] = value.round() as u8;
                changed = true;
            }
            ui.label(
                egui::RichText::new(format!("{:>3}", rgb[index]))
                    .size(9.0)
                    .color(palette.gray),
            );
        });
    }

    if changed {
        Some(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
    } else {
        None
    }
}

pub fn draw_cover(
    painter: &egui::Painter,
    rect: Rect,
    texture: Option<&TextureHandle>,
    palette: &Palette,
    seed: u64,
) {
    if let Some(texture) = texture {
        painter.add(egui::Shape::image(
            texture.id(),
            rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        ));
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, palette.line));
        return;
    }
    painter.rect_filled(rect, 0.0, palette.surface_high);
    let cells = 9;
    let step = rect.width() / cells as f32;
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    for y in 0..cells {
        for x in 0..cells {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let value = (state >> 33) as u32 % 100;
            if value < 34 {
                let color = if value < 4 {
                    palette.accent
                } else if value < 16 {
                    palette.gray
                } else {
                    palette.dim
                };
                let cell = Rect::from_min_size(
                    Pos2::new(
                        rect.left() + x as f32 * step + step * 0.30,
                        rect.top() + y as f32 * step + step * 0.30,
                    ),
                    Vec2::splat(step * 0.38),
                );
                painter.rect_filled(cell, 0.0, color);
            }
        }
    }
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, palette.line));
}

pub fn progress_bar(
    ui: &mut Ui,
    fraction: f32,
    palette: &Palette,
    height: f32,
) -> (Response, Option<f32>) {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        Sense::click_and_drag(),
    );
    let y = rect.center().y;
    let clamped = fraction.clamp(0.0, 1.0);
    ui.painter().line_segment(
        [
            egui::Pos2::new(rect.left(), y),
            egui::Pos2::new(rect.right(), y),
        ],
        Stroke::new(2.0_f32, palette.line),
    );
    let x = rect.left() + rect.width() * clamped;
    ui.painter().line_segment(
        [egui::Pos2::new(rect.left(), y), egui::Pos2::new(x, y)],
        Stroke::new(2.0_f32, palette.accent),
    );
    if response.hovered() || response.dragged() {
        ui.painter()
            .circle_filled(egui::Pos2::new(x, y), 4.0, palette.accent);
    }
    let value = response.interact_pointer_pos().and_then(|pos| {
        if rect.contains(pos) {
            Some(((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0))
        } else {
            None
        }
    });
    (response, value)
}

pub fn volume_bar(
    ui: &mut Ui,
    fraction: f32,
    palette: &Palette,
    width: f32,
) -> (Response, Option<f32>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::click_and_drag());
    let y = rect.center().y;
    ui.painter().line_segment(
        [
            egui::Pos2::new(rect.left(), y),
            egui::Pos2::new(rect.right(), y),
        ],
        Stroke::new(2.0_f32, palette.line),
    );
    let x = rect.left() + rect.width() * fraction.clamp(0.0, 1.0);
    ui.painter().line_segment(
        [egui::Pos2::new(rect.left(), y), egui::Pos2::new(x, y)],
        Stroke::new(2.0_f32, palette.text),
    );
    ui.painter()
        .circle_filled(egui::Pos2::new(x, y), 3.0, palette.text);
    let value = response.interact_pointer_pos().and_then(|pos| {
        if rect.contains(pos) {
            Some(((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0))
        } else {
            None
        }
    });
    (response, value)
}

pub fn section_title(ui: &mut Ui, text: &str, palette: &Palette) {
    ui.label(
        egui::RichText::new(spaced(text))
            .size(11.0)
            .color(palette.dim)
            .strong(),
    );
}

pub fn divider(ui: &mut Ui, palette: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, palette.line);
}
