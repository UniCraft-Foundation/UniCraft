//! Shared AI Engineering Assistant floating panel UI.

pub mod adapters;
pub mod session;

use adapters::{
    fieldcraft::handle_fieldcraft_query, pcbcraft::handle_pcbcraft_query,
    solidcraft::handle_solidcraft_query,
};
use egui::{Align, Color32, Context, Layout, Margin, Vec2};
use session::{MessageRole, SharedAssistantSession};
use unicraft_shared::WorkspaceType;

pub struct SharedAssistantPanel {
    pub open: bool,
    pub input_text: String,
    pub session: SharedAssistantSession,
}

impl SharedAssistantPanel {
    pub fn new() -> Self {
        Self {
            open: false, // Closed by default, opened via top bar button
            input_text: String::new(),
            session: SharedAssistantSession::new(),
        }
    }

    #[allow(dead_code)]
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn ui(&mut self, ctx: &Context, active_workspace: WorkspaceType) {
        if !self.open {
            return;
        }

        egui::Window::new("🤖 UniCraft Shared AI Assistant")
            .open(&mut self.open)
            .resizable(true)
            .default_size([380.0, 520.0])
            .min_size([300.0, 400.0])
            .anchor(egui::Align2::RIGHT_TOP, [-16.0, 48.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Active Context: {}",
                            active_workspace.full_title()
                        ))
                        .size(11.5)
                        .strong()
                        .color(Color32::from_rgb(0, 162, 232)),
                    );
                });

                ui.separator();

                let available_h = ui.available_height() - 56.0;
                egui::ScrollArea::vertical()
                    .max_height(available_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;

                        for msg in &self.session.messages {
                            let (bg_color, text_color, align) = match msg.role {
                                MessageRole::User => {
                                    (Color32::from_rgb(34, 46, 68), Color32::WHITE, Align::Max)
                                }
                                MessageRole::Assistant => (
                                    Color32::from_rgb(26, 32, 44),
                                    Color32::from_rgb(230, 240, 255),
                                    Align::Min,
                                ),
                                MessageRole::System => (
                                    Color32::from_rgb(22, 26, 34),
                                    Color32::from_rgb(170, 185, 205),
                                    Align::Min,
                                ),
                                MessageRole::ToolResult => (
                                    Color32::from_rgb(20, 36, 32),
                                    Color32::from_rgb(160, 230, 200),
                                    Align::Min,
                                ),
                            };

                            ui.allocate_ui_with_layout(
                                Vec2::new(ui.available_width(), 0.0),
                                Layout::top_down(align),
                                |ui| {
                                    egui::Frame::new()
                                        .fill(bg_color)
                                        .corner_radius(6.0)
                                        .inner_margin(Margin::same(8))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(&msg.content)
                                                    .size(12.0)
                                                    .color(text_color),
                                            );
                                        });
                                },
                            );
                        }
                    });

                ui.separator();

                ui.horizontal(|ui| {
                    let text_edit = ui.add_sized(
                        Vec2::new(ui.available_width() - 56.0, 30.0),
                        egui::TextEdit::singleline(&mut self.input_text)
                            .hint_text("Ask UniCraft Assistant..."),
                    );

                    let send_clicked = ui.button("Send").clicked();
                    let enter_pressed =
                        text_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    if (send_clicked || enter_pressed) && !self.input_text.trim().is_empty() {
                        let user_input = self.input_text.trim().to_string();
                        self.input_text.clear();

                        self.session
                            .add_user_message(user_input.clone(), active_workspace);

                        let response_text = match active_workspace {
                            WorkspaceType::MCAD => handle_solidcraft_query(&user_input),
                            WorkspaceType::ECAD => handle_pcbcraft_query(&user_input),
                            WorkspaceType::SIM => handle_fieldcraft_query(&user_input),
                            _ => format!(
                                "[{} Engine] Planned module query.",
                                active_workspace.name()
                            ),
                        };

                        self.session
                            .add_assistant_response(response_text, active_workspace);
                    }
                });
            });
    }
}
