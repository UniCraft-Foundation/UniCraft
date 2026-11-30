//! Central UniCraft Settings window and settings hierarchy adapter.

use egui::{Align, Color32, Context, Layout, Ui, Vec2};
use unicraft_shared::{ThemeMode, UniCraftConfig, WorkspaceType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Appearance,
    BackgroundGrid,
    FontsTypography,
    InterfaceScale,
    Navigation,
    AiAssistant,
    ProjectsFiles,
    SolidCraftSettings,
    PcbCraftSettings,
    FieldCraftSettings,
}

pub struct SettingsModal {
    pub open: bool,
    active_tab: SettingsTab,
}

impl SettingsModal {
    pub fn new() -> Self {
        Self {
            open: false,
            active_tab: SettingsTab::General,
        }
    }

    #[allow(dead_code)]
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn ui(&mut self, ctx: &Context, config: &mut UniCraftConfig) -> bool {
        if !self.open {
            return false;
        }

        let mut changed = false;
        let mut open = self.open;

        egui::Window::new("UniCraft Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([760.0, 520.0])
            .min_size([640.0, 440.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Left sidebar navigation
                    ui.allocate_ui_with_layout(
                        Vec2::new(180.0, ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_min_width(180.0);
                            ui.spacing_mut().item_spacing.y = 2.0;

                            ui.label(
                                egui::RichText::new("UNICRAFT GLOBAL")
                                    .size(10.5)
                                    .strong()
                                    .color(Color32::from_rgb(130, 145, 165)),
                            );
                            ui.add_space(4.0);

                            self.tab_button(ui, SettingsTab::General, "General");
                            self.tab_button(ui, SettingsTab::Appearance, "Appearance");
                            self.tab_button(ui, SettingsTab::BackgroundGrid, "Background & Grid");
                            self.tab_button(ui, SettingsTab::FontsTypography, "Fonts & Typography");
                            self.tab_button(ui, SettingsTab::InterfaceScale, "Interface Scale");
                            self.tab_button(ui, SettingsTab::Navigation, "Navigation");
                            self.tab_button(ui, SettingsTab::AiAssistant, "AI Assistant");
                            self.tab_button(ui, SettingsTab::ProjectsFiles, "Projects & Files");

                            ui.add_space(12.0);
                            ui.separator();
                            ui.add_space(4.0);

                            ui.label(
                                egui::RichText::new("WORKSPACES")
                                    .size(10.5)
                                    .strong()
                                    .color(Color32::from_rgb(130, 145, 165)),
                            );
                            ui.add_space(4.0);

                            self.tab_button(
                                ui,
                                SettingsTab::SolidCraftSettings,
                                "SolidCraft Settings",
                            );
                            self.tab_button(ui, SettingsTab::PcbCraftSettings, "PCBCraft Settings");
                            self.tab_button(
                                ui,
                                SettingsTab::FieldCraftSettings,
                                "FieldCraft Settings",
                            );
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
                                SettingsTab::Appearance => {
                                    changed |= self.ui_appearance(ui, config);
                                }
                                SettingsTab::BackgroundGrid => {
                                    changed |= self.ui_background_grid(ui, config);
                                }
                                SettingsTab::FontsTypography => {
                                    changed |= self.ui_fonts(ui, config);
                                }
                                SettingsTab::InterfaceScale => {
                                    changed |= self.ui_scale(ui, config);
                                }
                                SettingsTab::Navigation => {
                                    changed |= self.ui_navigation(ui, config);
                                }
                                SettingsTab::AiAssistant => {
                                    changed |= self.ui_ai(ui, config);
                                }
                                SettingsTab::ProjectsFiles => {
                                    changed |= self.ui_projects(ui, config);
                                }
                                SettingsTab::SolidCraftSettings => {
                                    self.ui_app_native(ui, WorkspaceType::SolidCraft);
                                }
                                SettingsTab::PcbCraftSettings => {
                                    self.ui_app_native(ui, WorkspaceType::PcbCraft);
                                }
                                SettingsTab::FieldCraftSettings => {
                                    self.ui_app_native(ui, WorkspaceType::FieldCraft);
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

    fn tab_button(&mut self, ui: &mut Ui, tab: SettingsTab, title: &str) {
        let selected = self.active_tab == tab;
        let text = if selected {
            egui::RichText::new(title).strong().color(Color32::WHITE)
        } else {
            egui::RichText::new(title).color(Color32::from_rgb(180, 190, 210))
        };

        let btn = egui::Button::new(text).corner_radius(4.0);
        if ui.add_sized([170.0, 26.0], btn).clicked() {
            self.active_tab = tab;
        }
    }

    fn ui_general(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("General Settings");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Default Startup Workspace").strong());
            ui.add_space(4.0);
            for &ws in &WorkspaceType::ALL {
                if ui
                    .radio_value(&mut config.default_workspace, ws, ws.full_title())
                    .changed()
                {
                    changed = true;
                }
            }
        });

        ui.add_space(12.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Application Load & Startup Options").strong());
            ui.add_space(4.0);

            if ui
                .checkbox(&mut config.solidcraft_enabled, "Enable SolidCraft (MCAD)")
                .changed()
            {
                changed = true;
            }
            if ui
                .checkbox(&mut config.pcbcraft_enabled, "Enable PCBCraft (ECAD)")
                .changed()
            {
                changed = true;
            }
            if ui
                .checkbox(&mut config.fieldcraft_enabled, "Enable FieldCraft (SIMS)")
                .changed()
            {
                changed = true;
            }
        });

        changed
    }

    fn ui_appearance(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Global Appearance");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Theme Mode:");
            if ui
                .selectable_value(&mut config.appearance.theme_mode, ThemeMode::Dark, "Dark")
                .changed()
                || ui
                    .selectable_value(&mut config.appearance.theme_mode, ThemeMode::Light, "Light")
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

        changed
    }

    fn ui_background_grid(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Background & Grid Preferences");
        ui.add_space(8.0);

        if ui
            .checkbox(&mut config.background_grid.show_grid, "Show Viewport Grid")
            .changed()
        {
            changed = true;
        }

        ui.horizontal(|ui| {
            ui.label("Grid Spacing:");
            if ui
                .add(
                    egui::DragValue::new(&mut config.background_grid.grid_spacing)
                        .range(0.1..=100.0),
                )
                .changed()
            {
                changed = true;
            }
        });

        changed
    }

    fn ui_fonts(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Fonts & Typography");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("UI Font Size:");
            if ui
                .add(egui::Slider::new(
                    &mut config.fonts.ui_font_size,
                    10.0..=20.0,
                ))
                .changed()
            {
                changed = true;
            }
        });

        changed
    }

    fn ui_scale(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Interface Scale & Density");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("UI Scale:");
            if ui
                .add(egui::Slider::new(&mut config.scale.ui_scale, 0.75..=2.0))
                .changed()
            {
                changed = true;
            }
        });

        changed
    }

    fn ui_navigation(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Navigation & Controls");
        ui.add_space(8.0);

        if ui
            .checkbox(
                &mut config.navigation.invert_zoom,
                "Invert Mouse Wheel Zoom",
            )
            .changed()
        {
            changed = true;
        }

        changed
    }

    fn ui_ai(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Shared AI Engineering Assistant");
        ui.add_space(8.0);

        if ui
            .checkbox(
                &mut config.ai_assistant.confirm_destructive,
                "Require Confirmation for Destructive Operations",
            )
            .changed()
        {
            changed = true;
        }

        changed
    }

    fn ui_projects(&mut self, ui: &mut Ui, config: &mut UniCraftConfig) -> bool {
        let mut changed = false;
        ui.heading("Projects & Files");
        ui.add_space(8.0);

        if ui
            .checkbox(&mut config.projects.autosave_enabled, "Enable Autosave")
            .changed()
        {
            changed = true;
        }

        changed
    }

    fn ui_app_native(&mut self, ui: &mut Ui, workspace: WorkspaceType) {
        ui.heading(format!("{} Native Settings", workspace.name()));
        ui.add_space(8.0);
        ui.label(format!(
            "Embedded native configuration parameters for {}. All settings persist in the application's configuration store.",
            workspace.full_title()
        ));
    }
}
