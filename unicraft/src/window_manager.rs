//! UniCraft Multi-Window Multi-Document Manager.

#![allow(dead_code)]

use fieldcraft_ui_egui::ModelApp;
use pcbcraft_app::PcbApp;
use solidcraft_engine::Session as SolidSession;
use solidcraft_ui_egui::{Services as SolidServices, SolveApp};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use unicraft_shared::{UcrfPackageBuilder, UcrfPackageReader, WorkspaceType};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

pub struct DocumentWindow {
    pub id: WindowId,
    pub title: String,
    pub workspace: WorkspaceType,
    pub document_name: String,
    pub is_dirty: bool,
    pub file_path: Option<PathBuf>,

    pub solidcraft: Option<SolveApp>,
    pub pcbcraft: Option<PcbApp>,
    pub fieldcraft: Option<ModelApp>,
}

impl DocumentWindow {
    pub fn new_solidcraft(id: WindowId, doc_name: &str) -> Self {
        let mut solve = SolveApp::new(SolidSession::default(), SolidServices::default());
        solve.embed_editor = true;
        solve.home.open = false;
        if !doc_name.is_empty() {
            solve.session.doc_mut().name = doc_name.to_string();
        }

        Self {
            id,
            title: format!(
                "{} — UniCraft",
                if doc_name.is_empty() {
                    "Untitled"
                } else {
                    doc_name
                }
            ),
            workspace: WorkspaceType::MCAD,
            document_name: if doc_name.is_empty() {
                "Untitled".to_string()
            } else {
                doc_name.to_string()
            },
            is_dirty: false,
            file_path: None,
            solidcraft: Some(solve),
            pcbcraft: None,
            fieldcraft: None,
        }
    }

    pub fn new_fieldcraft(id: WindowId, doc_name: &str) -> Self {
        let model = ModelApp::new(fieldcraft_engine::Session::default());

        Self {
            id,
            title: format!(
                "{} — UniCraft",
                if doc_name.is_empty() {
                    "Untitled"
                } else {
                    doc_name
                }
            ),
            workspace: WorkspaceType::SIM,
            document_name: if doc_name.is_empty() {
                "Untitled".to_string()
            } else {
                doc_name.to_string()
            },
            is_dirty: false,
            file_path: None,
            solidcraft: None,
            pcbcraft: None,
            fieldcraft: Some(model),
        }
    }

    pub fn new_pcbcraft(id: WindowId, cc: &eframe::CreationContext<'_>, doc_name: &str) -> Self {
        let pcb = PcbApp::new(cc);

        Self {
            id,
            title: format!(
                "{} — UniCraft",
                if doc_name.is_empty() {
                    "Untitled"
                } else {
                    doc_name
                }
            ),
            workspace: WorkspaceType::ECAD,
            document_name: if doc_name.is_empty() {
                "Untitled".to_string()
            } else {
                doc_name.to_string()
            },
            is_dirty: false,
            file_path: None,
            solidcraft: None,
            pcbcraft: Some(pcb),
            fieldcraft: None,
        }
    }
}

pub struct WindowManager {
    pub windows: HashMap<WindowId, DocumentWindow>,
    pub active_window_id: WindowId,
    pub next_id: u64,
}

impl WindowManager {
    pub fn new() -> Self {
        let mut mgr = Self {
            windows: HashMap::new(),
            active_window_id: WindowId(1),
            next_id: 2,
        };

        // Initialize primary default window
        let primary = DocumentWindow::new_solidcraft(WindowId(1), "Aircraft_A");
        mgr.windows.insert(WindowId(1), primary);
        mgr
    }

    pub fn active_window(&self) -> Option<&DocumentWindow> {
        self.windows.get(&self.active_window_id)
    }

    pub fn active_window_mut(&mut self) -> Option<&mut DocumentWindow> {
        self.windows.get_mut(&self.active_window_id)
    }

    pub fn create_window(
        &mut self,
        workspace: WorkspaceType,
        doc_name: &str,
        cc: Option<&eframe::CreationContext<'_>>,
    ) -> WindowId {
        let id = WindowId(self.next_id);
        self.next_id += 1;

        let window = match workspace {
            WorkspaceType::MCAD => DocumentWindow::new_solidcraft(id.clone(), doc_name),
            WorkspaceType::SIM => DocumentWindow::new_fieldcraft(id.clone(), doc_name),
            WorkspaceType::ECAD => {
                if let Some(cc) = cc {
                    DocumentWindow::new_pcbcraft(id.clone(), cc, doc_name)
                } else {
                    DocumentWindow::new_solidcraft(id.clone(), doc_name)
                }
            }
            _ => DocumentWindow::new_solidcraft(id.clone(), doc_name),
        };

        self.windows.insert(id.clone(), window);
        self.active_window_id = id.clone();
        id
    }

    pub fn switch_to_window(&mut self, id: WindowId) {
        if self.windows.contains_key(&id) {
            self.active_window_id = id;
        }
    }

    pub fn close_window(&mut self, id: &WindowId) {
        if self.windows.len() > 1 {
            self.windows.remove(id);
            if self.active_window_id == *id {
                self.active_window_id = self.windows.keys().next().cloned().unwrap_or(WindowId(1));
            }
        }
    }

    pub fn save_entire_project_ucrf(&self, destination_path: &Path) -> Result<(), String> {
        let mut builder =
            UcrfPackageBuilder::new("UniCraft Multi-Document Project", "project_main");

        for (id, win) in &self.windows {
            let doc_id = format!("doc_{}", id.0);
            match win.workspace {
                WorkspaceType::MCAD => {
                    if let Some(solve) = &win.solidcraft {
                        let bytes = serde_json::to_vec(&solve.session.doc).unwrap_or_default();
                        builder.add_document(
                            &doc_id,
                            WorkspaceType::MCAD,
                            &win.document_name,
                            "solidcraft",
                            bytes,
                            true,
                        );
                    }
                }
                WorkspaceType::SIM => {
                    if let Some(model) = &win.fieldcraft {
                        let bytes = serde_json::to_vec(&serde_json::json!({
                            "model_name": model.model_name(),
                        }))
                        .unwrap_or_default();
                        builder.add_document(
                            &doc_id,
                            WorkspaceType::SIM,
                            &win.document_name,
                            "fieldcraft",
                            bytes,
                            false,
                        );
                    }
                }
                WorkspaceType::ECAD => {
                    builder.add_document(
                        &doc_id,
                        WorkspaceType::ECAD,
                        &win.document_name,
                        "pcbcraft",
                        b"PCBCRAFT_DATA".to_vec(),
                        false,
                    );
                }
                _ => {}
            }
        }

        builder.save_to_file(destination_path)
    }

    pub fn open_project_ucrf(&mut self, package_path: &Path) -> Result<(), String> {
        let reader = UcrfPackageReader::open(package_path)?;

        self.windows.clear();
        for (i, doc_entry) in reader.manifest.documents.iter().enumerate() {
            let win_id = WindowId(i as u64 + 1);
            let mut window = match doc_entry.module {
                WorkspaceType::MCAD => {
                    DocumentWindow::new_solidcraft(win_id.clone(), &doc_entry.display_name)
                }
                WorkspaceType::SIM => {
                    DocumentWindow::new_fieldcraft(win_id.clone(), &doc_entry.display_name)
                }
                WorkspaceType::ECAD => {
                    DocumentWindow::new_solidcraft(win_id.clone(), &doc_entry.display_name)
                }
                _ => DocumentWindow::new_solidcraft(win_id.clone(), &doc_entry.display_name),
            };
            window.file_path = Some(package_path.to_path_buf());
            self.windows.insert(win_id.clone(), window);
        }

        if let Some(first_id) = self.windows.keys().next().cloned() {
            self.active_window_id = first_id;
        }

        Ok(())
    }
}
