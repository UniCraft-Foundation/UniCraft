//! Unified UniCraft Home Page implementation.
//! Provides a central launch, recent files, and sample projects showcase for MCAD, ECAD, SIM, CAM, and Data.

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use unicraft_shared::{RecentFileItem, UniCraftConfig, WorkspaceType, draw_workspace_icon};

pub struct UniCraftHomePage {
    pub open: bool,
    pub selected_section: HomeSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeSection {
    Start,
    RecentFiles,
    ModuleSamples,
}

pub struct SampleProject {
    pub name: &'static str,
    pub workspace: WorkspaceType,
    pub description: &'static str,
    pub path: Option<&'static str>,
}

pub const SAMPLES: &[SampleProject] = &[
    SampleProject {
        name: "Mechanical Arm Assembly",
        workspace: WorkspaceType::MCAD,
        description: "Multi-body mechanical arm assembly with parametric joints and STEP export model.",
        path: Some("samples/mcad_arm.solidcraft"),
    },
    SampleProject {
        name: "High-Power Motor Driver Board",
        workspace: WorkspaceType::ECAD,
        description: "4-layer PCB design with surface-mount power MOSFETs and KiCad compatibility.",
        path: Some("samples/ecad_driver.pcbcraft"),
    },
    SampleProject {
        name: "Thermal Plume & Flow Simulation",
        workspace: WorkspaceType::SIM,
        description: "3D fluid dynamics and conjugate heat transfer simulation of a PCB heat sink.",
        path: Some("samples/sim_thermal.fieldcraft"),
    },
    SampleProject {
        name: "CNC Toolpath Milling",
        workspace: WorkspaceType::CAM,
        description: "High-speed 3-axis CNC machining operation and G-code toolpath generation.",
        path: None,
    },
    SampleProject {
        name: "3D Stress Tensor Field",
        workspace: WorkspaceType::DATA,
        description: "Scientific visualization and post-processing of FEA stress tensor fields.",
        path: None,
    },
];

impl UniCraftHomePage {
    pub fn new() -> Self {
        Self {
            open: true,
            selected_section: HomeSection::Start,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> Option<HomePageAction> {
        if !self.open {
            return None;
        }

        let mut action = None;

        ui.horizontal(|ui| {
            // Left sidebar (UniCraft Green `#08872B`)
            let sidebar_width = 220.0;
            Frame::new()
                .fill(Color32::from_rgb(8, 135, 43)) // `#08872B`
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_min_width(sidebar_width);
                    ui.set_max_width(sidebar_width);
                    ui.set_min_height(ui.available_height());

                    ui.vertical(|ui| {
                        ui.add_space(8.0);
                        ui.heading(
                            egui::RichText::new("UniCraft")
                                .size(24.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new("Unified Engineering Platform")
                                .size(11.0)
                                .color(Color32::from_rgb(210, 240, 220)),
                        );

                        ui.add_space(24.0);
                        ui.separator();
                        ui.add_space(12.0);

                        self.sidebar_nav_button(ui, HomeSection::Start, "🚀 Start");
                        self.sidebar_nav_button(ui, HomeSection::RecentFiles, "📁 Recent Files");
                        self.sidebar_nav_button(
                            ui,
                            HomeSection::ModuleSamples,
                            "🎨 Module Samples",
                        );

                        ui.add_space(24.0);
                        ui.separator();
                        ui.add_space(12.0);

                        ui.label(
                            egui::RichText::new("WORKSPACES")
                                .size(10.0)
                                .strong()
                                .color(Color32::from_rgb(200, 235, 210)),
                        );
                        ui.add_space(6.0);

                        for &ws in &WorkspaceType::ALL {
                            if ui
                                .button(
                                    egui::RichText::new(format!("• {}", ws.full_title()))
                                        .size(11.5)
                                        .color(if ws.is_planned() {
                                            Color32::from_rgb(180, 215, 195)
                                        } else {
                                            Color32::WHITE
                                        }),
                                )
                                .clicked()
                                && !ws.is_planned()
                            {
                                action = Some(HomePageAction::SwitchWorkspace(ws));
                            }
                        }
                    });
                });

            // Main content area
            Frame::new()
                .fill(Color32::from_rgb(24, 28, 36))
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());

                    egui::ScrollArea::vertical().show(ui, |ui| match self.selected_section {
                        HomeSection::Start => {
                            if let Some(act) = self.render_start_section(ui, config) {
                                action = Some(act);
                            }
                        }
                        HomeSection::RecentFiles => {
                            if let Some(act) = self.render_recents_section(ui, config) {
                                action = Some(act);
                            }
                        }
                        HomeSection::ModuleSamples => {
                            if let Some(act) = self.render_samples_section(ui) {
                                action = Some(act);
                            }
                        }
                    });
                });
        });

        action
    }

    fn sidebar_nav_button(&mut self, ui: &mut Ui, section: HomeSection, label: &str) {
        let selected = self.selected_section == section;
        let text_color = if selected {
            Color32::from_rgb(8, 135, 43)
        } else {
            Color32::WHITE
        };
        let bg_color = if selected {
            Color32::WHITE
        } else {
            Color32::TRANSPARENT
        };

        let mut text = egui::RichText::new(label).size(13.5).color(text_color);
        if selected {
            text = text.strong();
        }

        let btn = egui::Button::new(text).fill(bg_color).corner_radius(6.0);

        if ui.add_sized([190.0, 32.0], btn).clicked() {
            self.selected_section = section;
        }
    }

    fn render_start_section(
        &mut self,
        ui: &mut Ui,
        config: &mut UniCraftConfig,
    ) -> Option<HomePageAction> {
        let mut action = None;

        ui.heading(
            egui::RichText::new("Start New Engineering Project")
                .size(22.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Choose an engineering discipline to begin a new document or import existing CAD files.")
                .size(13.0)
                .color(Color32::from_rgb(160, 175, 195)),
        );
        ui.add_space(20.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(16.0, 16.0);

            // New MCAD Document
            if self.render_action_card(
                ui,
                "MCAD Document",
                WorkspaceType::MCAD,
                "Parametric 3D Solid & Assembly Design",
                "Start MCAD",
            ) {
                action = Some(HomePageAction::NewDocument(WorkspaceType::MCAD));
            }

            // New ECAD Document
            if self.render_action_card(
                ui,
                "ECAD Document",
                WorkspaceType::ECAD,
                "Schematic Capture & PCB Layout",
                "Start ECAD",
            ) {
                action = Some(HomePageAction::NewDocument(WorkspaceType::ECAD));
            }

            // New SIM Document
            if self.render_action_card(
                ui,
                "SIM Model",
                WorkspaceType::SIM,
                "Finite Element Simulation & Mesh",
                "Start SIM",
            ) {
                action = Some(HomePageAction::NewDocument(WorkspaceType::SIM));
            }
        });

        ui.add_space(28.0);
        ui.separator();
        ui.add_space(16.0);

        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    Vec2::new(160.0, 36.0),
                    egui::Button::new(
                        egui::RichText::new("📂 Open Native File")
                            .size(13.0)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(8, 135, 43))
                    .corner_radius(6.0),
                )
                .clicked()
            {
                action = Some(HomePageAction::OpenNativeFile);
            }

            ui.add_space(12.0);

            if ui
                .add_sized(
                    Vec2::new(160.0, 36.0),
                    egui::Button::new(
                        egui::RichText::new("📥 Import CAD/ECAD")
                            .size(13.0)
                            .strong()
                            .color(Color32::from_rgb(220, 230, 245)),
                    )
                    .fill(Color32::from_rgb(40, 48, 65))
                    .corner_radius(6.0),
                )
                .clicked()
            {
                action = Some(HomePageAction::ImportFile);
            }
        });

        ui.add_space(28.0);
        ui.separator();
        ui.add_space(16.0);

        // Sub-section: Recent files summary
        ui.heading(
            egui::RichText::new("Recent Engineering Projects")
                .size(18.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.add_space(12.0);

        if let Some(act) = self.render_recent_files_list(ui, config, 5) {
            action = Some(act);
        }

        action
    }

    fn render_action_card(
        &self,
        ui: &mut Ui,
        title: &str,
        ws: WorkspaceType,
        subtitle: &str,
        btn_text: &str,
    ) -> bool {
        let card_size = Vec2::new(220.0, 160.0);
        let mut clicked = false;

        let (rect, response) = ui.allocate_exact_size(card_size, Sense::click());
        if response.clicked() {
            clicked = true;
        }

        let bg_fill = if response.hovered() {
            Color32::from_rgb(34, 42, 58)
        } else {
            Color32::from_rgb(26, 30, 42)
        };

        ui.painter().rect(
            rect,
            CornerRadius::same(8),
            bg_fill,
            Stroke::new(1.0, Color32::from_rgb(50, 60, 80)),
            StrokeKind::Inside,
        );

        let inner_rect = rect.shrink(12.0);
        ui.allocate_ui_with_layout(inner_rect.size(), Layout::top_down(Align::Min), |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let icon_box = Rect::from_min_size(ui.cursor().min, Vec2::splat(24.0));
                    draw_workspace_icon(ui, ws, icon_box, true);
                    ui.add_space(28.0);
                    ui.label(
                        egui::RichText::new(title)
                            .size(15.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                });
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(subtitle)
                        .size(11.5)
                        .color(Color32::from_rgb(150, 165, 185)),
                );
                ui.add_space(16.0);
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let _ = ui.add_sized(
                        Vec2::new(ui.available_width(), 28.0),
                        egui::Button::new(
                            egui::RichText::new(btn_text)
                                .size(12.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(8, 135, 43))
                        .corner_radius(4.0),
                    );
                });
            });
        });

        clicked
    }

    fn render_recents_section(
        &mut self,
        ui: &mut Ui,
        config: &mut UniCraftConfig,
    ) -> Option<HomePageAction> {
        ui.heading(
            egui::RichText::new("Recent Engineering Files")
                .size(22.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Access recently opened projects across all UniCraft modules.")
                .size(13.0)
                .color(Color32::from_rgb(160, 175, 195)),
        );
        ui.add_space(16.0);

        self.render_recent_files_list(ui, config, 20)
    }

    fn render_recent_files_list(
        &self,
        ui: &mut Ui,
        config: &UniCraftConfig,
        max_items: usize,
    ) -> Option<HomePageAction> {
        let mut action = None;

        if config.recent_files.is_empty() {
            ui.label(
                egui::RichText::new(
                    "No recent files yet. Open or start a project to build your history.",
                )
                .size(12.5)
                .color(Color32::from_rgb(130, 145, 165)),
            );
            return None;
        }

        for item in config.recent_files.iter().take(max_items) {
            let row_size = Vec2::new(ui.available_width(), 44.0);
            let (rect, response) = ui.allocate_exact_size(row_size, Sense::click());

            if response.clicked() {
                action = Some(HomePageAction::OpenRecentFile(item.clone()));
            }

            let bg = if response.hovered() {
                Color32::from_rgb(36, 44, 60)
            } else {
                Color32::from_rgb(26, 30, 40)
            };

            ui.painter().rect(
                rect,
                CornerRadius::same(6),
                bg,
                Stroke::new(1.0, Color32::from_rgb(45, 52, 68)),
                StrokeKind::Inside,
            );

            ui.allocate_ui_with_layout(
                rect.shrink(8.0).size(),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.horizontal(|ui| {
                        let icon_box = Rect::from_min_size(ui.cursor().min, Vec2::splat(22.0));
                        draw_workspace_icon(ui, item.workspace, icon_box, true);
                        ui.add_space(26.0);

                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(&item.name)
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.label(
                                egui::RichText::new(item.path.to_string_lossy())
                                    .size(10.5)
                                    .color(Color32::from_rgb(130, 145, 165)),
                            );
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(item.workspace.name())
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::from_rgb(8, 135, 43)),
                            );
                        });
                    });
                },
            );

            ui.add_space(4.0);
        }

        action
    }

    fn render_samples_section(&mut self, ui: &mut Ui) -> Option<HomePageAction> {
        let mut action = None;

        ui.heading(
            egui::RichText::new("UniCraft Module Samples")
                .size(22.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Explore pre-built sample engineering projects showcasing MCAD, ECAD, SIM, CAM, and Data capabilities.")
                .size(13.0)
                .color(Color32::from_rgb(160, 175, 195)),
        );
        ui.add_space(20.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(16.0, 16.0);

            for sample in SAMPLES {
                let card_size = Vec2::new(230.0, 180.0);
                let (rect, response) = ui.allocate_exact_size(card_size, Sense::click());

                if response.clicked() && !sample.workspace.is_planned() {
                    action = Some(HomePageAction::OpenSample(sample));
                }

                let bg = if response.hovered() && !sample.workspace.is_planned() {
                    Color32::from_rgb(36, 44, 60)
                } else if sample.workspace.is_planned() {
                    Color32::from_rgb(20, 24, 32)
                } else {
                    Color32::from_rgb(26, 30, 42)
                };

                ui.painter().rect(
                    rect,
                    CornerRadius::same(8),
                    bg,
                    Stroke::new(1.0, Color32::from_rgb(50, 60, 80)),
                    StrokeKind::Inside,
                );

                ui.allocate_ui_with_layout(
                    rect.shrink(12.0).size(),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                let icon_box =
                                    Rect::from_min_size(ui.cursor().min, Vec2::splat(22.0));
                                draw_workspace_icon(
                                    ui,
                                    sample.workspace,
                                    icon_box,
                                    !sample.workspace.is_planned(),
                                );
                                ui.add_space(26.0);
                                ui.label(
                                    egui::RichText::new(sample.workspace.name())
                                        .size(11.0)
                                        .strong()
                                        .color(if sample.workspace.is_planned() {
                                            Color32::from_rgb(180, 140, 40)
                                        } else {
                                            Color32::from_rgb(8, 135, 43)
                                        }),
                                );
                            });
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(sample.name)
                                    .size(14.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(sample.description)
                                    .size(11.0)
                                    .color(Color32::from_rgb(140, 155, 175)),
                            );
                            ui.add_space(12.0);
                            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                                let btn_label = if sample.workspace.is_planned() {
                                    "Planned Sample"
                                } else {
                                    "Open Sample"
                                };
                                let _ = ui.add_sized(
                                    Vec2::new(ui.available_width(), 26.0),
                                    egui::Button::new(
                                        egui::RichText::new(btn_label)
                                            .size(11.5)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(if sample.workspace.is_planned() {
                                        Color32::from_rgb(40, 48, 60)
                                    } else {
                                        Color32::from_rgb(8, 135, 43)
                                    })
                                    .corner_radius(4.0),
                                );
                            });
                        });
                    },
                );
            }
        });

        action
    }
}

pub enum HomePageAction {
    NewDocument(WorkspaceType),
    OpenNativeFile,
    ImportFile,
    OpenRecentFile(RecentFileItem),
    OpenSample(&'static SampleProject),
    SwitchWorkspace(WorkspaceType),
}
