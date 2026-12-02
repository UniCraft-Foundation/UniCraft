//! Central UniCraft Settings window and settings hierarchy adapter.

use egui::{Align, Color32, Context, CornerRadius, Layout, Sense, Stroke, StrokeKind, Ui, Vec2};
use unicraft_shared::{MousePreset, ThemeMode, UniCraftConfig, WorkspaceType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Workspace,
    MCAD,
    ECAD,
    SIM,
    CAM,
    Data,
    VersionControl,
    Advanced,
    PrivacyTelemetry,
}

pub struct SettingsModal {
    pub open: bool,
    active_tab: SettingsTab,
    selected_language: String,
}

impl SettingsModal {
    pub fn new() -> Self {
        Self {
            open: false,
            active_tab: SettingsTab::General,
            selected_language: "English (US)".to_string(),
        }
    }

    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn ui(&mut self, ctx: &Context, config: &mut UniCraftConfig) -> bool {
        if !self.open {
            return false;
        }

        let mut changed = false;
        let mut open = self.open;

        egui::Window::new("UniCraft Central Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([840.0, 580.0])
            .min_size([720.0, 500.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Left sidebar navigation
                    ui.allocate_ui_with_layout(
                        Vec2::new(200.0, ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_min_width(200.0);
                            ui.spacing_mut().item_spacing.y = 3.0;

                            ui.label(
                                egui::RichText::new("GLOBAL PREFERENCES")
                                    .size(10.0)
                                    .strong()
                                    .color(Color32::from_rgb(130, 145, 165)),
                            );
                            ui.add_space(4.0);

                            self.tab_button(ui, SettingsTab::General, "General & Appearance", false);
                            self.tab_button(ui, SettingsTab::Workspace, "Workspace & Layout", false);
                            self.tab_button(ui, SettingsTab::PrivacyTelemetry, "Privacy & Telemetry", false);

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(4.0);

                            ui.label(
                                egui::RichText::new("MODULE PREFERENCES")
                                    .size(10.0)
                                    .strong()
                                    .color(Color32::from_rgb(130, 145, 165)),
                            );
                            ui.add_space(4.0);

                            self.tab_button(ui, SettingsTab::MCAD, "MCAD (SolidCraft)", false);
                            self.tab_button(ui, SettingsTab::ECAD, "ECAD (PCBCraft)", false);
                            self.tab_button(ui, SettingsTab::SIM, "SIM (FieldCraft)", false);
                            self.tab_button(ui, SettingsTab::CAM, "CAM (Manufacturing)", true);
                            self.tab_button(ui, SettingsTab::Data, "Data (Scientific)", true);
                            self.tab_button(ui, SettingsTab::VersionControl, "Version Control (TREE)", true);

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(4.0);

                            self.tab_button(ui, SettingsTab::Advanced, "Advanced & System", false);
                        },
                    );

                    ui.separator();

                    // Right content area
                    ui.allocate_ui_with_layout(
                        ui.available_size(),
                        Layout::top_down(Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                                SettingsTab::General => {
                                    changed |= self.ui_general(ui, config);
                                }
                                SettingsTab::Workspace => {
                                    changed |= self.ui_workspace(ui, config);
                                }
                                SettingsTab::PrivacyTelemetry => {
                                    changed |= self.ui_privacy_telemetry(ui, config);
                                }
                                SettingsTab::MCAD => {
                                    changed |= self.ui_mcad(ui, config);
                                }
                                SettingsTab::ECAD => {
                                    changed |= self.ui_ecad(ui, config);
                                }
                                SettingsTab::SIM => {
                                    changed |= self.ui_sim(ui, config);
                                }
                                SettingsTab::CAM | SettingsTab::Data | SettingsTab::VersionControl => {
                                    ui.heading("Planned Module");
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("Preferences for this planned module will be available when the module is officially released.")
                                            .color(Color32::from_rgb(180, 140, 40)),
                                    );
                                }
                                SettingsTab::Advanced => {
                                    changed |= self.ui_advanced(ui, config);
                                }
                            });
                        },
                    );
                });
            });

        self.open = open;
        if changed {
            let _ = config.save();
        }

        changed
    }

    fn tab_button(&mut self, ui: &mut Ui, tab: SettingsTab, title: &str, is_planned: bool) {
        let selected = self.active_tab == tab && !is_planned;
        let text_color = if is_planned {
            Color32::from_rgb(100, 110, 125)
        } else if selected {
            Color32::WHITE
        } else {
            Color32::from_rgb(180, 190, 210)
        };

        let bg_color = if selected {
            Color32::from_rgb(34, 44, 62)
        } else if is_planned {
            Color32::from_rgb(18, 22, 30)
        } else {
            Color32::TRANSPARENT
        };

        let stroke = if selected {
            Stroke::new(1.2, Color32::from_rgb(8, 135, 43))
        } else {
            Stroke::NONE
        };

        let (rect, response) = ui.allocate_exact_size(Vec2::new(190.0, 26.0), Sense::click());
        if response.clicked() && !is_planned {
            self.active_tab = tab;
        }

        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            bg_color,
            stroke,
            StrokeKind::Inside,
        );

        ui.allocate_ui_with_layout(
            rect.shrink(4.0).size(),
            Layout::left_to_right(Align::Center),
            |ui| {
                let mut text = egui::RichText::new(title).size(12.0).color(text_color);
                if selected {
                    text = text.strong();
                }
                ui.label(text);
                if is_planned {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Planned")
                                .size(9.5)
                                .color(Color32::from_rgb(180, 140, 40)),
                        );
                    });
                }
            },
        );
    }

    fn ui_general(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("General Preferences");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Appearance & Themes").strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Theme Mode:");
                if ui
                    .selectable_value(&mut config.appearance.theme_mode, ThemeMode::Dark, "Dark")
                    .changed()
                    || ui
                        .selectable_value(
                            &mut config.appearance.theme_mode,
                            ThemeMode::Light,
                            "Light",
                        )
                        .changed()
                    || ui
                        .selectable_value(
                            &mut config.appearance.theme_mode,
                            ThemeMode::System,
                            "System",
                        )
                        .changed()
                {
                    changed = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Application Language:");
                egui::ComboBox::from_id_salt("lang_combo")
                    .selected_text(&self.selected_language)
                    .show_ui(ui, |ui| {
                        for lang in [
                            "English (US)",
                            "German (Deutsch)",
                            "French (Français)",
                            "Spanish (Español)",
                            "Japanese (日本語)",
                            "Chinese (中文)",
                        ] {
                            if ui
                                .selectable_label(self.selected_language == lang, lang)
                                .clicked()
                            {
                                self.selected_language = lang.to_string();
                            }
                        }
                    });
            });
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("UI Scaling & Typography").strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("UI Font Size:");
                if ui
                    .add(
                        egui::Slider::new(&mut config.fonts.ui_font_size, 10.0..=20.0)
                            .suffix(" pt"),
                    )
                    .changed()
                {
                    changed = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Interface Scale:");
                if ui
                    .add(egui::Slider::new(&mut config.scale.ui_scale, 0.75..=2.0).step_by(0.05))
                    .changed()
                {
                    changed = true;
                }
            });
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Navigation & Mouse Presets").strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Navigation Preset:");
                if ui
                    .selectable_value(
                        &mut config.navigation.mouse_preset,
                        MousePreset::MCAD,
                        "MCAD",
                    )
                    .changed()
                    || ui
                        .selectable_value(
                            &mut config.navigation.mouse_preset,
                            MousePreset::KiCad,
                            "KiCad / ECAD",
                        )
                        .changed()
                    || ui
                        .selectable_value(
                            &mut config.navigation.mouse_preset,
                            MousePreset::Blender,
                            "Blender",
                        )
                        .changed()
                    || ui
                        .selectable_value(
                            &mut config.navigation.mouse_preset,
                            MousePreset::SolidWorks,
                            "SolidWorks",
                        )
                        .changed()
                {
                    changed = true;
                }
            });
            if ui
                .checkbox(
                    &mut config.navigation.invert_zoom,
                    "Invert Mouse Wheel Zoom Direction",
                )
                .changed()
            {
                changed = true;
            }
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Startup Behavior & Default Workspace").strong());
            ui.add_space(4.0);
            for &ws in &[WorkspaceType::MCAD, WorkspaceType::SIM, WorkspaceType::ECAD] {
                if ui
                    .radio_value(&mut config.default_workspace, ws, ws.full_title())
                    .changed()
                {
                    changed = true;
                }
            }
        });

        changed
    }

    fn ui_workspace(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Workspace & Panel Architecture");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Persistent Panel Layout").strong());
            ui.add_space(4.0);
            ui.label("UniCraft uses a persistent application shell to eliminate module-switching layout wiggles.");
            ui.label("Tree panel, workbench panel, history panel, top bar and viewport maintain identical, stable dimensions across MCAD, ECAD, and SIM.");
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Default Viewport Background & Grid").strong());
            ui.add_space(4.0);
            ui.label("• Default Scene Background: SIM Dark `#181C24` (24, 28, 36) across all module viewports.");
            if ui.checkbox(&mut config.background_grid.show_grid, "Show Viewport Grid").changed() {
                changed = true;
            }
            ui.horizontal(|ui| {
                ui.label("Grid Spacing:");
                if ui.add(egui::DragValue::new(&mut config.background_grid.grid_spacing).range(0.1..=100.0).suffix(" mm")).changed() {
                    changed = true;
                }
            });
        });

        changed
    }

    fn ui_mcad(&mut self, ui: &mut Ui, _config: &mut UniCraftConfig) -> bool {
        let changed = false;
        ui.heading("MCAD (Mechanical CAD) Preferences");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Sketching Preferences").strong());
            ui.add_space(4.0);
            ui.label("• Default sketch display scale: 275% (x2.75 baseline display zoom)");
            ui.label("• Finish Sketch button styling: UniCraft Green (`#08872B`)");
            ui.label("• Sketch plane auto-alignment & constraint snapping active");
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Modeling & Precision").strong());
            ui.add_space(4.0);
            ui.label("• Primary unit system: Millimeters (mm)");
            ui.label("• Precision & Tolerance: 0.001 mm");
            ui.label("• STEP export geometry sync enabled for SIM integration");
        });

        changed
    }

    fn ui_ecad(&mut self, ui: &mut Ui, _config: &mut UniCraftConfig) -> bool {
        let changed = false;
        ui.heading("ECAD (Electronic CAD) Preferences");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Schematic & PCB Layout").strong());
            ui.add_space(4.0);
            ui.label("• Default grid snap: 1.27 mm (50 mil)");
            ui.label("• Net classes & DRC rules enabled");
            ui.label("• KiCad format interchange & 3D PCB rendering active");
        });

        changed
    }

    fn ui_sim(&mut self, ui: &mut Ui, _config: &mut UniCraftConfig) -> bool {
        let changed = false;
        ui.heading("SIM (Simulation) Preferences");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Solver & Mesh Parameters").strong());
            ui.add_space(4.0);
            ui.label("• Default viewport background: SIM Dark (`#181C24`)");
            ui.label("• Automatic hex-mesh octree refinement enabled");
            ui.label("• FEA / FEM linear static & modal solver active");
        });

        changed
    }

    fn ui_advanced(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Advanced & System");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Shared AI Assistant").strong());
            ui.add_space(4.0);
            if ui
                .checkbox(
                    &mut config.ai_assistant.confirm_destructive,
                    "Require Confirmation for Destructive Operations",
                )
                .changed()
            {
                changed = true;
            }
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Performance & Hardware Acceleration").strong());
            ui.add_space(4.0);
            ui.label("• Hardware Acceleration: Wgpu GPU pipeline active");
            ui.label("• Parallel Threading: Multi-threaded engine workers active");
            ui.label("• Memory Cache: Automated mesh & geometry caching enabled");
        });

        changed
    }

    fn ui_privacy_telemetry(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Privacy & Telemetry Controls");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Telemetry Status").strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Status:");
                if ui
                    .selectable_value(
                        &mut config.telemetry.consent_status,
                        unicraft_shared::ConsentStatus::Enabled,
                        "Enabled",
                    )
                    .changed()
                    || ui
                        .selectable_value(
                            &mut config.telemetry.consent_status,
                            unicraft_shared::ConsentStatus::Disabled,
                            "Disabled",
                        )
                        .changed()
                    || ui
                        .selectable_value(
                            &mut config.telemetry.consent_status,
                            unicraft_shared::ConsentStatus::Custom,
                            "Custom",
                        )
                        .changed()
                {
                    unicraft_shared::update_consent(&config.telemetry);
                    changed = true;
                }
            });
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Collected Data Categories").strong());
            ui.add_space(4.0);
            if ui
                .checkbox(
                    &mut config.telemetry.consent_categories.usage_analytics,
                    "Anonymous Feature & Module Usage Analytics",
                )
                .changed()
            {
                changed = true;
            }
            if ui
                .checkbox(
                    &mut config.telemetry.consent_categories.performance_metrics,
                    "Application Performance & Latency Buckets",
                )
                .changed()
            {
                changed = true;
            }
            if ui
                .checkbox(
                    &mut config.telemetry.consent_categories.crash_reports,
                    "Sanitized Crash & Exception Reports",
                )
                .changed()
            {
                changed = true;
            }
            if ui
                .checkbox(
                    &mut config.telemetry.consent_categories.locale_info,
                    "Country & Language Localization Preferences",
                )
                .changed()
            {
                changed = true;
            }
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Installation Identifier").strong());
            ui.add_space(4.0);
            ui.label(format!(
                "Installation ID: {}",
                config.telemetry.installation_id
            ));
            ui.add_space(4.0);
            if ui.button("Reset / Rotate Installation ID").clicked() {
                config.telemetry.installation_id = unicraft_shared::generate_installation_uuid();
                unicraft_shared::update_consent(&config.telemetry);
                changed = true;
            }
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Privacy Principles & Commitments").strong());
            ui.add_space(4.0);
            ui.label("• Zero CAD / PCB / Simulation geometry collection.");
            ui.label("• Zero file path or project name logging.");
            ui.label("• Strict server-side and client-side metadata allowlists.");
            ui.label("• Raw IP addresses are discarded at Edge boundary.");
        });

        changed
    }
}
