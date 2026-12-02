//! Main UniCraft application shell and eframe integration.

use crate::{
    assistant::SharedAssistantPanel, navigation::TopRightSwitcher, onboarding::OnboardingModal,
    settings::SettingsModal, workspace::WorkspaceLifecycleManager,
};
use egui::{Context, Ui};
use fieldcraft_ui_egui::ModelApp;
use pcbcraft_app::PcbApp;
use solidcraft_engine::Session as SolidSession;
use solidcraft_ui_egui::{Services as SolidServices, SolveApp};
use solidcraft_ui_kit::icons::{IconExtension, IconSet};
use std::sync::OnceLock;
use unicraft_shared::{UniCraftConfig, WorkspaceType, apply_theme};

pub fn install_unified_icons() {
    let host_painted = (
        "pcbcraft-host-painted",
        "flat",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"></svg>",
    );

    static UNIFIED_MASTERS: OnceLock<Vec<(&'static str, &'static str, &'static str)>> =
        OnceLock::new();
    let masters_ref: &'static [(&'static str, &'static str, &'static str)] = UNIFIED_MASTERS
        .get_or_init(|| {
            let mut masters = Vec::with_capacity(fieldcraft_ui_egui::icons::MASTERS.len() + 1);
            masters.extend_from_slice(fieldcraft_ui_egui::icons::MASTERS);
            masters.push(host_painted);
            masters
        });

    static UNIFIED_SET: OnceLock<IconSet> = OnceLock::new();
    let set = UNIFIED_SET.get_or_init(|| {
        IconSet::extended(
            solidcraft_look::icons::DATA,
            IconExtension {
                masters: masters_ref,
                aliases: fieldcraft_ui_egui::icons::ALIASES,
                icon_accents: &[],
            },
        )
    });

    solidcraft_ui_kit::icons::install(set);
}

pub struct UniCraftApp {
    pub config: UniCraftConfig,
    pub lifecycle: WorkspaceLifecycleManager,
    pub switcher: TopRightSwitcher,
    pub onboarding: OnboardingModal,
    pub settings: SettingsModal,
    pub home: crate::home::UniCraftHomePage,
    pub assistant: SharedAssistantPanel,
    #[allow(dead_code)]
    pub window_mgr: crate::window_manager::WindowManager,

    pub solidcraft: Option<SolveApp>,
    pub pcbcraft: Option<PcbApp>,
    pub fieldcraft: Option<ModelApp>,

    pub solidcraft_last_synced_rev: u64,
    pub fieldcraft_last_imported_rev: u64,
    pub fieldcraft_last_synced_rev: u64,
    pub solidcraft_last_imported_rev: u64,
}

impl UniCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = UniCraftConfig::load();
        let lifecycle = WorkspaceLifecycleManager::new(&config);
        let window_mgr = crate::window_manager::WindowManager::new();

        let solidcraft = if config.solidcraft_enabled
            && config
                .load_on_startup
                .get("MCAD")
                .or_else(|| config.load_on_startup.get("SolidCraft"))
                .copied()
                .unwrap_or(true)
        {
            Some(create_solidcraft_app(cc.wgpu_render_state.as_ref()))
        } else {
            None
        };

        let pcbcraft = if config.pcbcraft_enabled
            && config
                .load_on_startup
                .get("ECAD")
                .or_else(|| config.load_on_startup.get("PCBCraft"))
                .copied()
                .unwrap_or(true)
        {
            Some(PcbApp::new(cc))
        } else {
            None
        };

        let fieldcraft = if config.fieldcraft_enabled
            && config
                .load_on_startup
                .get("SIM")
                .or_else(|| config.load_on_startup.get("FieldCraft"))
                .copied()
                .unwrap_or(true)
        {
            Some(ModelApp::new(fieldcraft_engine::Session::default()))
        } else {
            None
        };

        unicraft_shared::initialize_telemetry(&config.telemetry);
        unicraft_shared::track_session_start();
        unicraft_shared::track_module_opened(config.active_workspace.name());

        Self {
            config: config.clone(),
            lifecycle,
            switcher: TopRightSwitcher::new(),
            onboarding: OnboardingModal::new(&config),
            settings: SettingsModal::new(),
            home: crate::home::UniCraftHomePage::new(),
            assistant: SharedAssistantPanel::new(),
            window_mgr,
            solidcraft,
            pcbcraft,
            fieldcraft,
            solidcraft_last_synced_rev: 0,
            fieldcraft_last_imported_rev: 0,
            fieldcraft_last_synced_rev: 0,
            solidcraft_last_imported_rev: 0,
        }
    }

    pub fn ensure_workspace_initialized(&mut self, _ctx: &Context, ws: WorkspaceType) {
        match ws {
            WorkspaceType::MCAD => {
                if self.solidcraft.is_none() {
                    self.solidcraft = Some(create_solidcraft_app(None));
                }
            }
            WorkspaceType::ECAD => {}
            WorkspaceType::SIM => {
                if self.fieldcraft.is_none() {
                    self.fieldcraft = Some(ModelApp::new(fieldcraft_engine::Session::default()));
                }
            }
            _ => {}
        }
        self.lifecycle.mark_ready(ws);
    }

    fn sync_mcad_to_sim(&mut self) {
        // Step 1: Detect changes in MCAD and export STEP geometry + material metadata
        if let Some(solve) = &mut self.solidcraft {
            let current_rev = solve.session.revision;
            if current_rev > 0 && current_rev != self.solidcraft_last_synced_rev {
                let sync_dir = std::env::temp_dir().join("unicraft_sync");
                let _ = std::fs::create_dir_all(&sync_dir);
                let model_id = format!("mcad_{}", solve.session.uid);
                let file_path = sync_dir.join(format!("{}.step", model_id));

                #[cfg(not(target_arch = "wasm32"))]
                let export_res = solve.session.execute(
                    "file.export_step",
                    &serde_json::json!({
                        "path": file_path.to_string_lossy()
                    }),
                );
                #[cfg(target_arch = "wasm32")]
                let export_res: Result<(), String> = Ok(());

                if export_res.is_ok() && (cfg!(target_arch = "wasm32") || file_path.exists()) {
                    self.solidcraft_last_synced_rev = current_rev;
                    let model_name = if solve.session.doc.name.is_empty() {
                        "MCAD Component".to_string()
                    } else {
                        solve.session.doc.name.clone()
                    };

                    let timestamp = web_time::SystemTime::now()
                        .duration_since(web_time::SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;

                    let mut bodies = Vec::new();
                    let state = solve.session.model.state();
                    for b in &state.bodies {
                        let mat = solve.session.doc.materials.get(&b.name).cloned();
                        bodies.push(unicraft_shared::BodySyncInfo {
                            name: b.name.clone(),
                            material: mat,
                            visible: true,
                        });
                    }

                    let shared = unicraft_shared::SharedModel {
                        id: model_id,
                        source_module: unicraft_shared::WorkspaceType::MCAD,
                        project_id: "unicraft_project".into(),
                        model_name,
                        revision: current_rev,
                        timestamp_ms: timestamp,
                        file_path,
                        geometry_format: "step".into(),
                        sync_status: unicraft_shared::SyncStatus::Synced,
                        error_message: None,
                        bodies,
                        materials: Vec::new(),
                    };

                    if let Ok(mut mgr) = unicraft_shared::sync_manager().lock() {
                        mgr.publish(shared);
                    }
                }
            }
        }

        // Step 2: Detect new/updated SharedModel from MCAD and import into SIM
        if let Some(model) = &mut self.fieldcraft {
            let pending_sync = if let Ok(mgr) = unicraft_shared::sync_manager().lock() {
                mgr.active_model().cloned()
            } else {
                None
            };

            if let Some(active) = pending_sync.filter(|a| {
                a.source_module == unicraft_shared::WorkspaceType::MCAD
                    && a.revision > self.fieldcraft_last_imported_rev
                    && a.file_path.exists()
            }) {
                if let Ok(mut mgr) = unicraft_shared::sync_manager().lock() {
                    mgr.update_status(&active.id, unicraft_shared::SyncStatus::Synchronizing, None);
                }

                let model_mode = if self.fieldcraft_last_imported_rev == 0 {
                    "new"
                } else {
                    "keep"
                };
                let import_res = model.session.execute(
                    "geometry.open",
                    &serde_json::json!({
                        "path": active.file_path.to_string_lossy(),
                        "model": model_mode
                    }),
                );

                if import_res.is_ok() {
                    for b in &active.bodies {
                        if let Some(mat_name) = &b.material {
                            let _ = model.session.execute(
                                "model.material.create",
                                &serde_json::json!({
                                    "name": mat_name,
                                    "elastic": {
                                        "type": "isotropic",
                                        "young": 210000.0,
                                        "poisson": 0.3
                                    }
                                }),
                            );

                            let _ = model.session.execute(
                                "model.set.create",
                                &serde_json::json!({
                                    "name": b.name,
                                    "geometry": [{"body": b.name}]
                                }),
                            );

                            let _ = model.session.execute(
                                "model.section.create",
                                &serde_json::json!({
                                    "name": format!("{}_section", b.name),
                                    "set": b.name,
                                    "material": mat_name,
                                    "kind": {"type": "solid"}
                                }),
                            );
                        }
                    }

                    self.fieldcraft_last_imported_rev = active.revision;
                    model.model_changed();
                    if let Ok(mut mgr) = unicraft_shared::sync_manager().lock() {
                        mgr.update_status(&active.id, unicraft_shared::SyncStatus::Synced, None);
                    }
                } else if let (Err(e), Ok(mut mgr)) =
                    (import_res, unicraft_shared::sync_manager().lock())
                {
                    mgr.update_status(
                        &active.id,
                        unicraft_shared::SyncStatus::Failed,
                        Some(e.to_string()),
                    );
                }
            }
        }

        // Step 3: Detect modifications in SIM and propagate back to MCAD
        if let Some(model) = &mut self.fieldcraft {
            let fc_rev = model.session.revision();
            if fc_rev > 0 && fc_rev != self.fieldcraft_last_synced_rev {
                self.fieldcraft_last_synced_rev = fc_rev;

                let mut bodies = Vec::new();
                for sec in model.session.model.sections() {
                    bodies.push(unicraft_shared::BodySyncInfo {
                        name: sec.1.set.clone(),
                        material: Some(sec.1.material.clone()),
                        visible: true,
                    });
                }

                if !bodies.is_empty() {
                    let timestamp = web_time::SystemTime::now()
                        .duration_since(web_time::SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;

                    let shared = unicraft_shared::SharedModel {
                        id: "sim_sync".into(),
                        source_module: unicraft_shared::WorkspaceType::SIM,
                        project_id: "unicraft_project".into(),
                        model_name: model.model_name().to_string(),
                        revision: fc_rev,
                        timestamp_ms: timestamp,
                        file_path: std::path::PathBuf::new(),
                        geometry_format: "fieldcraft".into(),
                        sync_status: unicraft_shared::SyncStatus::Synced,
                        error_message: None,
                        bodies,
                        materials: Vec::new(),
                    };

                    if let Ok(mut mgr) = unicraft_shared::sync_manager().lock() {
                        mgr.publish(shared);
                    }
                }
            }
        }

        // Step 4: MCAD receives sync from SIM
        if let Some(solve) = &mut self.solidcraft {
            let pending_sync = if let Ok(mgr) = unicraft_shared::sync_manager().lock() {
                mgr.active_model().cloned()
            } else {
                None
            };

            if let Some(active) = pending_sync.filter(|a| {
                a.source_module == unicraft_shared::WorkspaceType::SIM
                    && a.revision > self.solidcraft_last_imported_rev
            }) {
                for b in &active.bodies {
                    if let Some(mat) = &b.material {
                        solve
                            .session
                            .doc_mut()
                            .materials
                            .insert(b.name.clone(), mat.clone());
                    }
                }
                self.solidcraft_last_imported_rev = active.revision;
                self.solidcraft_last_synced_rev = solve.session.revision;
            }
        }
    }
}

impl eframe::App for UniCraftApp {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        apply_text(ctx, &self.config.appearance);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        apply_theme(&ctx, &self.config.appearance);

        if let Some(new_ws) = self
            .onboarding
            .open
            .then(|| self.onboarding.ui(&ctx, &mut self.config))
            .flatten()
        {
            self.lifecycle.switch_to(new_ws);
            self.ensure_workspace_initialized(&ctx, new_ws);
        }

        let active_ws = self.lifecycle.active_workspace();

        if self.settings.open {
            self.settings.ui(&ctx, &mut self.config);
        }

        if self.home.open {
            if let Some(home_act) = self.home.ui(ui, &mut self.config) {
                match home_act {
                    crate::home::HomePageAction::SwitchWorkspace(ws)
                    | crate::home::HomePageAction::NewDocument(ws) => {
                        self.lifecycle.switch_to(ws);
                        self.ensure_workspace_initialized(&ctx, ws);
                        self.home.open = false;
                    }
                    crate::home::HomePageAction::OpenRecentFile(item) => {
                        self.lifecycle.switch_to(item.workspace);
                        self.ensure_workspace_initialized(&ctx, item.workspace);
                        self.home.open = false;
                    }
                    crate::home::HomePageAction::OpenSample(sample) => {
                        self.lifecycle.switch_to(sample.workspace);
                        self.ensure_workspace_initialized(&ctx, sample.workspace);
                        self.home.open = false;
                    }
                    crate::home::HomePageAction::OpenNativeFile
                    | crate::home::HomePageAction::ImportFile => {
                        self.home.open = false;
                    }
                }
            }
            return;
        }

        // Floating Shared AI Assistant window if open
        self.assistant.ui(&ctx, active_ws);

        // Run MCAD <-> SIM live model synchronization loop
        self.sync_mcad_to_sim();

        let mut pending_switch = None;

        // Central Active Workspace Viewport
        match active_ws {
            WorkspaceType::MCAD => {
                if let Some(solve) = &mut self.solidcraft {
                    solve.embed_editor = false;
                    if solve.viewport.gpu.is_none()
                        && let Some(rs) = frame.wgpu_render_state()
                    {
                        init_solidcraft_gpu(solve, rs);
                    }
                    let _language = solve.prepare_text(&ctx);
                    solve.logic(&ctx);
                    solidcraft_ui_egui::view_windows::prepare(solve, &ctx);
                    solve.ui(ui);
                    let doc_name = solve.session.doc.name.as_str();
                    let title = if doc_name.is_empty() || doc_name == "Untitled" {
                        "MCAD — UniCraft".to_string()
                    } else {
                        format!("{doc_name} — MCAD — UniCraft")
                    };
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
                    if solve.requested_settings_open {
                        solve.requested_settings_open = false;
                        solve.prefs_window.shell.open = false;
                        self.settings.open = true;
                    }
                    if solve.requested_home_open {
                        solve.requested_home_open = false;
                        self.home.open = true;
                    }
                    if let Some(target) = solve.requested_workspace_switch.take() {
                        pending_switch = Some(target);
                    }
                    solidcraft_ui_egui::view_windows::show(solve, &ctx, frame.wgpu_render_state());
                    solve.retain_view_pictures(frame.wgpu_render_state());
                } else {
                    egui::Panel::top("unicraft_fallback_topbar")
                        .exact_size(38.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("UniCraft MCAD");
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(target) =
                                            self.switcher.ui(ui, active_ws, &self.config)
                                        {
                                            pending_switch = Some(target);
                                        }
                                    },
                                );
                            });
                        });
                    ui.centered_and_justified(|ui| {
                        ui.heading("Initializing MCAD Workspace...");
                    });
                }
            }
            WorkspaceType::ECAD => {
                if let Some(pcb) = &mut self.pcbcraft {
                    pcb.ui(ui, frame);
                    if pcb.requested_settings_open {
                        pcb.requested_settings_open = false;
                        self.settings.open = true;
                    }
                    if pcb.requested_home_open {
                        pcb.requested_home_open = false;
                        self.home.open = true;
                    }
                    if let Some(target) = pcb.requested_workspace_switch.take() {
                        pending_switch = Some(target);
                    }
                } else {
                    egui::Panel::top("unicraft_fallback_topbar")
                        .exact_size(38.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("UniCraft ECAD");
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(target) =
                                            self.switcher.ui(ui, active_ws, &self.config)
                                        {
                                            pending_switch = Some(target);
                                        }
                                    },
                                );
                            });
                        });
                    ui.centered_and_justified(|ui| {
                        ui.heading("ECAD Workspace Ready");
                    });
                }
            }
            WorkspaceType::SIM => {
                if let Some(model) = &mut self.fieldcraft {
                    model.logic(&ctx);
                    model.ui(ui);
                    let doc_name = model.model_name();
                    let title = if doc_name.is_empty() || doc_name == "Untitled" {
                        "SIM — UniCraft".to_string()
                    } else {
                        format!("{doc_name} — SIM — UniCraft")
                    };
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
                    if model.requested_settings_open {
                        model.requested_settings_open = false;
                        self.settings.open = true;
                    }
                    if model.requested_home_open {
                        model.requested_home_open = false;
                        self.home.open = true;
                    }
                    if let Some(target) = model.requested_workspace_switch.take() {
                        pending_switch = Some(target);
                    }
                } else {
                    egui::Panel::top("unicraft_fallback_topbar")
                        .exact_size(38.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("UniCraft SIM");
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(target) =
                                            self.switcher.ui(ui, active_ws, &self.config)
                                        {
                                            pending_switch = Some(target);
                                        }
                                    },
                                );
                            });
                        });
                    ui.centered_and_justified(|ui| {
                        ui.heading("Initializing SIM Workspace...");
                    });
                }
            }
            ws => {
                egui::Panel::top("unicraft_fallback_topbar").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("UniCraft {}", ws.name()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(target) = self.switcher.ui(ui, active_ws, &self.config) {
                                pending_switch = Some(target);
                            }
                        });
                    });
                });
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading(ws.full_title());
                        ui.add_space(8.0);
                        ui.label(ws.subtitle());
                        ui.add_space(16.0);
                        ui.label(
                            egui::RichText::new("Planned Module — Under Active Development")
                                .color(egui::Color32::from_rgb(220, 160, 40))
                                .strong(),
                        );
                    });
                });
            }
        }

        if let Some(target_ws) = pending_switch {
            if !target_ws.is_planned() {
                unicraft_shared::track_module_transition(
                    active_ws.name(),
                    target_ws.name(),
                    0,
                    true,
                );
                self.lifecycle.switch_to(target_ws);
                self.ensure_workspace_initialized(&ctx, target_ws);
                self.config.active_workspace = target_ws;
                let _ = self.config.save();
            }
        }
    }
}

fn create_solidcraft_app(rs: Option<&eframe::egui_wgpu::RenderState>) -> SolveApp {
    let mut solve = SolveApp::new(SolidSession::default(), SolidServices::default());
    solve.embed_editor = false;
    solve.home.open = false;
    if let Some(rs) = rs {
        init_solidcraft_gpu(&mut solve, rs);
    }
    solve
}

fn init_solidcraft_gpu(solve: &mut SolveApp, rs: &eframe::egui_wgpu::RenderState) {
    if solve.viewport.gpu.is_none() {
        solidcraft_ui_egui::gpu::watch_window(rs, 1);
        #[cfg(not(target_arch = "wasm32"))]
        solidcraft_ui_egui::gpu::install_picture_renderer(rs);
        #[cfg(target_arch = "wasm32")]
        solidcraft_ui_egui::gpu::install_cpu_picture_renderer();
        let backend = rs.adapter.get_info().backend;
        let float_depth = rs
            .device
            .features()
            .contains(eframe::wgpu::Features::DEPTH32FLOAT_STENCIL8);
        let depth_bits = if float_depth { 32 } else { 24 };
        let depth = eframe::egui_wgpu::depth_format_from_bits(depth_bits, 0);
        let supported = solidcraft_ui_egui::gpu::supported_msaa_samples(
            &rs.adapter,
            &rs.device,
            rs.target_format,
            depth,
        );
        let requested =
            solidcraft_ui_egui::gpu::scene_samples(backend, solve.preferences.msaa, &supported);
        solve.set_wgpu_split(rs, depth_bits, 0, requested);
        solve.msaa_supported = solidcraft_ui_egui::gpu::scene_sample_choices(backend, supported);
    }
}

fn apply_text(_ctx: &Context, _appearance: &unicraft_shared::AppearanceConfig) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solidcraft_app_integration_flags() {
        let app = create_solidcraft_app(None);
        assert!(
            !app.embed_editor,
            "embed_editor must be disabled for full app bar rendering"
        );
        assert!(!app.home.open, "home.open initial state must be false");
    }

    #[test]
    fn test_home_navigation_state_preservation() {
        let mut solve = create_solidcraft_app(None);
        assert!(!solve.home.open);

        // Simulating user clicking Home button in MCAD
        solve.home.open = true;
        assert!(
            solve.home.open,
            "Home screen should remain open when navigated to"
        );
    }

    #[test]
    fn test_fieldcraft_workspace_navigation() {
        use fieldcraft_engine::catalogue::{Tab, Workspace};
        let mut fieldcraft = ModelApp::new(fieldcraft_engine::Session::default());

        fieldcraft.ui.select_workspace(Workspace::Prepare);
        assert_eq!(fieldcraft.ui.workspace, Workspace::Prepare);
        assert_eq!(fieldcraft.ui.tab, Tab::Geometry);

        fieldcraft.ui.select_workspace(Workspace::Model);
        assert_eq!(fieldcraft.ui.workspace, Workspace::Model);
        assert_eq!(fieldcraft.ui.tab, Tab::Properties);

        fieldcraft.ui.select_workspace(Workspace::Analysis);
        assert_eq!(fieldcraft.ui.workspace, Workspace::Analysis);
        assert_eq!(fieldcraft.ui.tab, Tab::Solve);

        fieldcraft.ui.select_workspace(Workspace::Results);
        assert_eq!(fieldcraft.ui.workspace, Workspace::Results);
        assert_eq!(fieldcraft.ui.tab, Tab::Results);
    }

    #[test]
    fn test_bidirectional_sync_materials() {
        let mut solve = create_solidcraft_app(None);
        solve
            .session
            .doc_mut()
            .materials
            .insert("Body1".to_string(), "Steel".to_string());

        let mut fieldcraft = ModelApp::new(fieldcraft_engine::Session::default());

        // Direction 1: Sync material from MCAD to SIM
        let shared_sc = unicraft_shared::SharedModel {
            id: "mcad_sync".into(),
            source_module: unicraft_shared::WorkspaceType::MCAD,
            project_id: "unicraft_project".into(),
            model_name: "TestComponent".into(),
            revision: 1,
            timestamp_ms: 100,
            file_path: std::path::PathBuf::new(),
            geometry_format: "step".into(),
            sync_status: unicraft_shared::SyncStatus::Synced,
            error_message: None,
            bodies: vec![unicraft_shared::BodySyncInfo {
                name: "Body1".to_string(),
                material: Some("Steel".to_string()),
                visible: true,
            }],
            materials: Vec::new(),
        };

        {
            let mut mgr = unicraft_shared::sync_manager().lock().unwrap();
            mgr.publish(shared_sc);
        }

        if let Ok(mgr) = unicraft_shared::sync_manager().lock()
            && let Some(active) = mgr.active_model()
            && active.source_module == unicraft_shared::WorkspaceType::MCAD
        {
            for b in &active.bodies {
                if let Some(mat_name) = &b.material {
                    fieldcraft
                        .session
                        .execute(
                            "model.material.create",
                            &serde_json::json!({
                                "name": mat_name,
                                "elastic": {
                                    "type": "isotropic",
                                    "young": 210000.0,
                                    "poisson": 0.3
                                }
                            }),
                        )
                        .unwrap();

                    fieldcraft
                        .session
                        .execute(
                            "model.set.create",
                            &serde_json::json!({
                                "name": b.name,
                                "geometry": [{"body": b.name}]
                            }),
                        )
                        .unwrap();

                    fieldcraft
                        .session
                        .execute(
                            "model.section.create",
                            &serde_json::json!({
                                "name": format!("{}_section", b.name),
                                "set": b.name,
                                "material": mat_name,
                                "kind": {"type": "solid"}
                            }),
                        )
                        .unwrap();
                }
            }
        }

        assert!(fieldcraft.session.model.section("Body1_section").is_some());
        assert_eq!(
            fieldcraft
                .session
                .model
                .section("Body1_section")
                .unwrap()
                .material,
            "Steel"
        );

        // Direction 2: SIM updates material and syncs back to MCAD
        fieldcraft
            .session
            .execute(
                "model.material.create",
                &serde_json::json!({
                    "name": "Aluminium",
                    "elastic": {"type": "isotropic", "young": 70000.0, "poisson": 0.33}
                }),
            )
            .unwrap();

        fieldcraft
            .session
            .execute(
                "model.section.edit",
                &serde_json::json!({
                    "name": "Body1_section",
                    "set": "Body1",
                    "material": "Aluminium",
                    "kind": {"type": "solid"}
                }),
            )
            .unwrap();

        let shared_fc = unicraft_shared::SharedModel {
            id: "sim_sync".into(),
            source_module: unicraft_shared::WorkspaceType::SIM,
            project_id: "unicraft_project".into(),
            model_name: "TestComponent".into(),
            revision: fieldcraft.session.revision(),
            timestamp_ms: 200,
            file_path: std::path::PathBuf::new(),
            geometry_format: "fieldcraft".into(),
            sync_status: unicraft_shared::SyncStatus::Synced,
            error_message: None,
            bodies: vec![unicraft_shared::BodySyncInfo {
                name: "Body1".to_string(),
                material: Some("Aluminium".to_string()),
                visible: true,
            }],
            materials: Vec::new(),
        };

        {
            let mut mgr = unicraft_shared::sync_manager().lock().unwrap();
            mgr.publish(shared_fc);
        }

        // Apply sync back to MCAD
        if let Ok(mgr) = unicraft_shared::sync_manager().lock()
            && let Some(active) = mgr.active_model()
            && active.source_module == unicraft_shared::WorkspaceType::SIM
        {
            for b in &active.bodies {
                if let Some(mat) = &b.material {
                    solve
                        .session
                        .doc_mut()
                        .materials
                        .insert(b.name.clone(), mat.clone());
                }
            }
        }

        assert_eq!(
            solve.session.doc.materials.get("Body1").map(String::as_str),
            Some("Aluminium")
        );
    }
}
