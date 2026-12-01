//! Unified top-right application switcher for UniCraft.

use egui::{Align, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use unicraft_shared::{UniCraftConfig, WorkspaceType, draw_workspace_icon};

pub struct TopRightSwitcher {
    pub hovered_workspace: Option<WorkspaceType>,
}

impl TopRightSwitcher {
    pub fn new() -> Self {
        Self {
            hovered_workspace: None,
        }
    }

    pub fn ui(
        &mut self,
        ui: &mut Ui,
        active_ws: WorkspaceType,
        config: &UniCraftConfig,
    ) -> Option<WorkspaceType> {
        let mut new_selection = None;

        let mut ordered_workspaces = vec![active_ws];
        for &ws in &WorkspaceType::ALL {
            if ws != active_ws && config.is_workspace_enabled(ws) {
                ordered_workspaces.push(ws);
            }
        }

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;

            for &ws in &ordered_workspaces {
                let is_active = ws == active_ws;
                let is_planned = ws.is_planned();

                let item_size = if is_active {
                    Vec2::new(115.0, 28.0)
                } else if is_planned {
                    Vec2::new(72.0, 28.0)
                } else {
                    Vec2::new(32.0, 28.0)
                };

                let (rect, response) = ui.allocate_exact_size(item_size, Sense::click());

                if response.clicked() && !is_active && !is_planned {
                    new_selection = Some(ws);
                }

                if response.hovered() {
                    self.hovered_workspace = Some(ws);
                }

                let bg_color = if is_active {
                    Color32::from_rgb(34, 44, 62)
                } else if is_planned {
                    if response.hovered() {
                        Color32::from_rgb(30, 36, 48)
                    } else {
                        Color32::from_rgb(20, 24, 34)
                    }
                } else if response.hovered() {
                    Color32::from_rgb(40, 48, 65)
                } else {
                    Color32::from_rgb(26, 30, 42)
                };

                let border_stroke = if is_active {
                    Stroke::new(1.2, Color32::from_rgb(0, 162, 232))
                } else if is_planned {
                    Stroke::new(1.0, Color32::from_rgb(60, 70, 90))
                } else {
                    Stroke::new(1.0, Color32::from_rgb(50, 58, 76))
                };

                ui.painter().rect(
                    rect,
                    CornerRadius::same(6),
                    bg_color,
                    border_stroke,
                    StrokeKind::Inside,
                );

                if is_active {
                    let icon_box = Rect::from_min_size(
                        Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0),
                        Vec2::splat(20.0),
                    );
                    draw_workspace_icon(ui, ws, icon_box, true);

                    let text_size = Vec2::new(rect.width() - 32.0, rect.height());
                    ui.allocate_ui_with_layout(
                        text_size,
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(
                                egui::RichText::new(ws.name())
                                    .size(12.5)
                                    .strong()
                                    .color(Color32::from_rgb(240, 245, 255)),
                            );
                        },
                    );
                } else if is_planned {
                    let icon_box = Rect::from_min_size(
                        Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0),
                        Vec2::splat(20.0),
                    );
                    draw_workspace_icon(ui, ws, icon_box, false);

                    let text_size = Vec2::new(rect.width() - 28.0, rect.height());
                    ui.allocate_ui_with_layout(
                        text_size,
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(
                                egui::RichText::new(ws.name())
                                    .size(11.0)
                                    .color(Color32::from_rgb(140, 150, 165)),
                            );
                        },
                    );

                    response.on_hover_text(format!(
                        "{}\n{}\nStatus: Planned",
                        ws.full_title(),
                        ws.subtitle()
                    ));
                } else {
                    let icon_box = Rect::from_center_size(rect.center(), Vec2::splat(20.0));
                    draw_workspace_icon(ui, ws, icon_box, false);

                    response.on_hover_text(format!("Switch to {}", ws.full_title()));
                }
            }
        });

        new_selection
    }
}
