//! UniCraft Unified Project Container (.ucrf) Package Specification & Save Engine.

use crate::events::WorkspaceType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub const UCRF_VERSION: &str = "1.0.0";
pub const MANIFEST_PATH: &str = "project-manifest.json";
pub const RELATIONSHIPS_PATH: &str = "relationships/document-links.json";
pub const METADATA_PATH: &str = "metadata/versions.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub unicraft_version: String,
    pub project_name: String,
    pub project_id: String,
    pub created_timestamp_ms: u64,
    pub modified_timestamp_ms: u64,
    pub documents: Vec<DocumentEntry>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentEntry {
    pub id: String,
    pub module: WorkspaceType,
    pub display_name: String,
    pub internal_path: String,
    pub format: String,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentLink {
    pub source_doc_id: String,
    pub target_doc_id: String,
    pub link_type: String, // e.g. "mcad_to_sim_geometry"
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RelationshipManifest {
    pub links: Vec<DocumentLink>,
}

pub struct UcrfPackageBuilder {
    manifest: ProjectManifest,
    relationships: RelationshipManifest,
    document_bytes: HashMap<String, Vec<u8>>,
    asset_bytes: HashMap<String, Vec<u8>>,
}

impl UcrfPackageBuilder {
    pub fn new(project_name: &str, project_id: &str) -> Self {
        let timestamp = web_time::SystemTime::now()
            .duration_since(web_time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        Self {
            manifest: ProjectManifest {
                unicraft_version: UCRF_VERSION.to_string(),
                project_name: project_name.to_string(),
                project_id: project_id.to_string(),
                created_timestamp_ms: timestamp,
                modified_timestamp_ms: timestamp,
                documents: Vec::new(),
                metadata: HashMap::new(),
            },
            relationships: RelationshipManifest::default(),
            document_bytes: HashMap::new(),
            asset_bytes: HashMap::new(),
        }
    }

    pub fn add_document(
        &mut self,
        doc_id: &str,
        module: WorkspaceType,
        display_name: &str,
        file_ext: &str,
        content: Vec<u8>,
        is_primary: bool,
    ) -> String {
        let module_dir = match module {
            WorkspaceType::MCAD => "mcad",
            WorkspaceType::ECAD => "ecad",
            WorkspaceType::SIM => "sim",
            WorkspaceType::CAM => "cam",
            WorkspaceType::DATA => "data",
            WorkspaceType::TREE => "tree",
        };

        let internal_path = format!("documents/{}/{}.{}", module_dir, doc_id, file_ext);

        self.manifest.documents.push(DocumentEntry {
            id: doc_id.to_string(),
            module,
            display_name: display_name.to_string(),
            internal_path: internal_path.clone(),
            format: file_ext.to_string(),
            is_primary,
        });

        self.document_bytes.insert(internal_path.clone(), content);
        internal_path
    }

    pub fn add_link(&mut self, source_id: &str, target_id: &str, link_type: &str) {
        self.relationships.links.push(DocumentLink {
            source_doc_id: source_id.to_string(),
            target_doc_id: target_id.to_string(),
            link_type: link_type.to_string(),
            metadata: HashMap::new(),
        });
    }

    pub fn add_asset(&mut self, relative_path: &str, bytes: Vec<u8>) {
        let internal_path = format!("assets/{}", relative_path.trim_start_matches('/'));
        self.asset_bytes.insert(internal_path, bytes);
    }

    pub fn save_to_file(&self, destination_path: &Path) -> Result<(), String> {
        let temp_path = destination_path.with_extension("ucrf.tmp");

        let file =
            File::create(&temp_path).map_err(|e| format!("Failed to create package file: {e}"))?;
        let mut zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        // 1. Manifest
        let manifest_json =
            serde_json::to_string_pretty(&self.manifest).map_err(|e| e.to_string())?;
        zip.start_file(MANIFEST_PATH, options)
            .map_err(|e| e.to_string())?;
        zip.write_all(manifest_json.as_bytes())
            .map_err(|e| e.to_string())?;

        // 2. Relationships
        let rel_json =
            serde_json::to_string_pretty(&self.relationships).map_err(|e| e.to_string())?;
        zip.start_file(RELATIONSHIPS_PATH, options)
            .map_err(|e| e.to_string())?;
        zip.write_all(rel_json.as_bytes())
            .map_err(|e| e.to_string())?;

        // 3. Metadata
        let meta_json = serde_json::to_string_pretty(&serde_json::json!({
            "unicraft_version": UCRF_VERSION,
            "saved_at_ms": self.manifest.modified_timestamp_ms,
        }))
        .map_err(|e| e.to_string())?;
        zip.start_file(METADATA_PATH, options)
            .map_err(|e| e.to_string())?;
        zip.write_all(meta_json.as_bytes())
            .map_err(|e| e.to_string())?;

        // 4. Documents
        for (path, bytes) in &self.document_bytes {
            zip.start_file(path, options).map_err(|e| e.to_string())?;
            zip.write_all(bytes).map_err(|e| e.to_string())?;
        }

        // 5. Assets
        for (path, bytes) in &self.asset_bytes {
            zip.start_file(path, options).map_err(|e| e.to_string())?;
            zip.write_all(bytes).map_err(|e| e.to_string())?;
        }

        zip.finish()
            .map_err(|e| format!("Failed to finalize package ZIP: {e}"))?;

        // Atomic swap
        std::fs::rename(&temp_path, destination_path)
            .map_err(|e| format!("Failed atomic save swap: {e}"))?;

        Ok(())
    }
}

pub struct UcrfPackageReader {
    pub manifest: ProjectManifest,
    pub relationships: RelationshipManifest,
    document_data: HashMap<String, Vec<u8>>,
    #[allow(dead_code)]
    asset_data: HashMap<String, Vec<u8>>,
}

impl UcrfPackageReader {
    pub fn open(package_path: &Path) -> Result<Self, String> {
        let file = File::open(package_path).map_err(|e| format!("Failed to open package: {e}"))?;
        let mut archive =
            ZipArchive::new(file).map_err(|e| format!("Invalid ZIP container format: {e}"))?;

        let manifest_str = {
            let mut manifest_file = archive
                .by_name(MANIFEST_PATH)
                .map_err(|_| "Missing project-manifest.json in .ucrf package".to_string())?;
            let mut s = String::new();
            manifest_file
                .read_to_string(&mut s)
                .map_err(|e| e.to_string())?;
            s
        };
        let manifest: ProjectManifest =
            serde_json::from_str(&manifest_str).map_err(|e| format!("Corrupt manifest: {e}"))?;

        let relationships = {
            if let Ok(mut rel_file) = archive.by_name(RELATIONSHIPS_PATH) {
                let mut rel_str = String::new();
                let _ = rel_file.read_to_string(&mut rel_str);
                serde_json::from_str(&rel_str).unwrap_or_default()
            } else {
                RelationshipManifest::default()
            }
        };

        let mut document_data = HashMap::new();
        let mut asset_data = HashMap::new();

        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().map_err(|e| e.to_string())?.to_string();
            if name.starts_with("documents/") {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                document_data.insert(name, buf);
            } else if name.starts_with("assets/") {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                asset_data.insert(name, buf);
            }
        }

        Ok(Self {
            manifest,
            relationships,
            document_data,
            asset_data,
        })
    }

    pub fn get_document_content(&self, doc_entry: &DocumentEntry) -> Option<&[u8]> {
        self.document_data
            .get(&doc_entry.internal_path)
            .map(|v| v.as_slice())
    }

    pub fn get_asset_bytes(&self, relative_path: &str) -> Option<&[u8]> {
        let key = format!("assets/{}", relative_path.trim_start_matches('/'));
        self.asset_data.get(&key).map(|v| v.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ucrf_package_creation_and_reading() {
        let temp_dir = std::env::temp_dir().join("ucrf_test");
        let _ = std::fs::create_dir_all(&temp_dir);
        let ucrf_file = temp_dir.join("test_project.ucrf");

        let mut builder = UcrfPackageBuilder::new("Aircraft Project", "proj_123");
        let sc_doc_id = builder.add_document(
            "aircraft_A",
            WorkspaceType::MCAD,
            "Aircraft A Wing",
            "step",
            b"STEP_GEOMETRY_DATA".to_vec(),
            true,
        );
        let fc_doc_id = builder.add_document(
            "aircraft_A_flow",
            WorkspaceType::SIM,
            "Aircraft A Flow",
            "fieldcraft",
            b"SIMULATION_DATA".to_vec(),
            false,
        );
        builder.add_link(&sc_doc_id, &fc_doc_id, "mcad_to_sim_geometry");
        builder.add_asset("logo.png", b"IMAGE_BYTES".to_vec());

        builder.save_to_file(&ucrf_file).unwrap();
        assert!(ucrf_file.exists());

        let reader = UcrfPackageReader::open(&ucrf_file).unwrap();
        assert_eq!(reader.manifest.project_name, "Aircraft Project");
        assert_eq!(reader.manifest.documents.len(), 2);
        assert_eq!(reader.relationships.links.len(), 1);

        let sc_doc = reader
            .manifest
            .documents
            .iter()
            .find(|d| d.module == WorkspaceType::MCAD)
            .unwrap();
        let content = reader.get_document_content(sc_doc).unwrap();
        assert_eq!(content, b"STEP_GEOMETRY_DATA");

        let asset = reader.get_asset_bytes("logo.png").unwrap();
        assert_eq!(asset, b"IMAGE_BYTES");

        let _ = std::fs::remove_file(&ucrf_file);
    }
}
