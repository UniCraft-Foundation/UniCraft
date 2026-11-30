//! First-launch onboarding workspace selection dialog.

use egui::{Align, Color32, Context, CornerRadius, Layout, Pos2, Rect, Stroke, StrokeKind, Vec2};
use unicraft_shared::{UniCraftConfig, WorkspaceType, draw_workspace_icon};

pub struct OnboardingModal {
    pub open: bool,
    selected: WorkspaceType,
}

impl OnboardingModal {
    pub fn new(config: &UniCraftConfig) -> Self {
        Self {
            open: config.first_launch,
            selected: config.default_workspace,
        }
    }

    pub fn ui(&mut self, ctx: &Context, config: &mut UniCraftConfig) -> Option<WorkspaceType> {
        if !self.open {
            return None;
        }

        let mut chosen = None;

        egui::Window::new("Welcome to UniCraft")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([680.0, 440.0])
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    ui.heading(
                        egui::RichText::new("Welcome to UniCraft")
                            .size(24.0)
                            .strong()
                            .color(Color32::from_rgb(240, 245, 255)),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Choose your primary engineering workspace.")
                            .size(15.0)
                            .color(Color32::from_rgb(160, 175, 200)),
                    );
                });

                ui.add_space(20.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;

                    for &ws in &WorkspaceType::ALL {
                        let is_selected = self.selected == ws;
                        let card_size = Vec2::new(204.0, 240.0);

                        let (rect, response) =
                            ui.allocate_exact_size(card_size, egui::Sense::click());
                        if response.clicked() {
                            self.selected = ws;
                        }

                        let bg_fill = if is_selected {
                            Color32::from_rgb(32, 42, 60)
                        } else if response.hovered() {
                            Color32::from_rgb(28, 34, 46)
                        } else {
                            Color32::from_rgb(22, 26, 36)
                        };

                        let stroke = if is_selected {
                            Stroke::new(2.0, Color32::from_rgb(0, 162, 232))
                        } else {
                            Stroke::new(1.0, Color32::from_rgb(45, 52, 68))
                        };

                        ui.painter().rect(
                            rect,
                            CornerRadius::same(8),
                            bg_fill,
                            stroke,
                            StrokeKind::Inside,
                        );

                        let card_rect = rect.shrink(12.0);
                        let icon_box = Rect::from_center_size(
                            Pos2::new(card_rect.center().x, card_rect.min.y + 24.0),
                            Vec2::splat(48.0),
                        );

                        draw_workspace_icon(ui, ws, icon_box, is_selected);

                        let text_rect = Rect::from_min_max(
                            Pos2::new(card_rect.min.x, card_rect.min.y + 60.0),
                            card_rect.max,
                        );

                        ui.allocate_ui_with_layout(
                            text_rect.size(),
                            Layout::top_down(Align::Center),
                            |ui| {
                                ui.label(
                                    egui::RichText::new(ws.name())
                                        .size(17.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(ws.subtitle())
                                        .size(11.5)
                                        .color(Color32::from_rgb(150, 165, 185)),
                                );

                                if is_selected {
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("✓ Primary Workspace")
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::from_rgb(0, 162, 232)),
                                    );
                                }
                            },
                        );
                    }
                });

                ui.add_space(24.0);

                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_sized(
                                Vec2::new(160.0, 36.0),
                                egui::Button::new(
                                    egui::RichText::new("Launch UniCraft")
                                        .size(14.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(0, 140, 215))
                                .corner_radius(6.0),
                            )
                            .clicked()
                        {
                            config.first_launch = false;
                            config.default_workspace = self.selected;
                            config.active_workspace = self.selected;
                            let _ = config.save();
                            self.open = false;
                            chosen = Some(self.selected);
                        }

                        ui.label(
                            egui::RichText::new(
                                "You can switch workspaces anytime in the top bar.",
                            )
                            .size(11.5)
                            .color(Color32::from_rgb(130, 145, 165)),
                        );
                    });
                });
            });

        chosen
    }
}
