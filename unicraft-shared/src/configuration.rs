//! Central UniCraft configuration and preferences.

use crate::events::WorkspaceType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridStyle {
    Lines,
    Dots,
    Mesh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiDensity {
    Compact,
    Normal,
    Comfortable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MousePreset {
    MCAD,
    KiCad,
    Blender,
    SolidWorks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub theme_mode: ThemeMode,
    pub primary_accent: [u8; 3],
    pub dark_background: [u8; 3],
    pub light_background: [u8; 3],
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            primary_accent: [8, 135, 43], // UniCraft Green `#08872B`
            dark_background: [24, 28, 36],
            light_background: [240, 242, 245],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundGridConfig {
    pub show_grid: bool,
    pub grid_spacing: f32,
    pub grid_scale: f32,
    pub grid_style: GridStyle,
    pub custom_background_color: [u8; 3],
    pub use_custom_background: bool,
}

impl Default for BackgroundGridConfig {
    fn default() -> Self {
        Self {
            show_grid: true,
            grid_spacing: 10.0,
            grid_scale: 1.0,
            grid_style: GridStyle::Lines,
            custom_background_color: [24, 28, 36], // SIM default background
            use_custom_background: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontsTypographyConfig {
    pub font_family: String,
    pub ui_font_size: f32,
    pub text_scale: f32,
}

impl Default for FontsTypographyConfig {
    fn default() -> Self {
        Self {
            font_family: "Inter, System-UI, sans-serif".to_string(),
            ui_font_size: 13.0,
            text_scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceScaleConfig {
    pub ui_scale: f32,
    pub icon_scale: f32,
    pub density: UiDensity,
}

impl Default for InterfaceScaleConfig {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            icon_scale: 1.0,
            density: UiDensity::Normal,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationConfig {
    pub mouse_preset: MousePreset,
    pub invert_zoom: bool,
    pub rotate_sensitivity: f32,
    pub pan_sensitivity: f32,
}

impl Default for NavigationConfig {
    fn default() -> Self {
        Self {
            mouse_preset: MousePreset::MCAD,
            invert_zoom: false,
            rotate_sensitivity: 1.0,
            pan_sensitivity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAssistantConfig {
    pub provider: String,
    pub api_key: String,
    pub model: String,
    pub auto_context: bool,
    pub confirm_destructive: bool,
}

impl Default for AiAssistantConfig {
    fn default() -> Self {
        Self {
            provider: "Local MCP / On-Device".to_string(),
            api_key: String::new(),
            model: "default".to_string(),
            auto_context: true,
            confirm_destructive: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectsFilesConfig {
    pub default_project_dir: PathBuf,
    pub autosave_enabled: bool,
    pub autosave_interval_secs: u64,
}

impl Default for ProjectsFilesConfig {
    fn default() -> Self {
        let default_dir = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            default_project_dir: default_dir.join("UniCraftProjects"),
            autosave_enabled: true,
            autosave_interval_secs: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFileItem {
    pub name: String,
    pub path: PathBuf,
    pub workspace: WorkspaceType,
    pub last_opened_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsentStatus {
    Enabled,
    Disabled,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryCategories {
    pub usage_analytics: bool,
    pub performance_metrics: bool,
    pub crash_reports: bool,
    pub locale_info: bool,
}

impl Default for TelemetryCategories {
    fn default() -> Self {
        Self {
            usage_analytics: true,
            performance_metrics: true,
            crash_reports: true,
            locale_info: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConfig {
    pub installation_id: String,
    pub consent_status: ConsentStatus,
    pub consent_categories: TelemetryCategories,
    pub consent_updated_at: u64,
    pub policy_version: String,
    pub user_country_override: Option<String>,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            installation_id: generate_installation_uuid(),
            consent_status: ConsentStatus::Enabled,
            consent_categories: TelemetryCategories::default(),
            consent_updated_at: 0,
            policy_version: "1.0.0".to_string(),
            user_country_override: None,
        }
    }
}

pub fn generate_installation_uuid() -> String {
    use web_time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seed1 = now.as_nanos();
    let ptr = &now as *const _ as usize as u128;
    let combined = seed1 ^ (ptr << 32) ^ 0x9e3779b97f4a7c15;

    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (combined & 0xffffffff) as u32,
        ((combined >> 32) & 0xffff) as u16,
        ((combined >> 48) & 0x0fff) as u16,
        (((combined >> 60) & 0x3fff) | 0x8000) as u16,
        (combined >> 64) as u64 & 0xffffffffffff
    )
}

/// Central UniCraft application settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniCraftConfig {
    pub first_launch: bool,
    pub default_workspace: WorkspaceType,
    pub active_workspace: WorkspaceType,

    /// Application load/unload and enable status.
    pub solidcraft_enabled: bool,
    pub pcbcraft_enabled: bool,
    pub fieldcraft_enabled: bool,
    pub load_on_startup: HashMap<String, bool>,

    pub appearance: AppearanceConfig,
    pub background_grid: BackgroundGridConfig,
    pub fonts: FontsTypographyConfig,
    pub scale: InterfaceScaleConfig,
    pub navigation: NavigationConfig,
    pub ai_assistant: AiAssistantConfig,
    pub projects: ProjectsFilesConfig,
    pub telemetry: TelemetryConfig,
    #[serde(default)]
    pub recent_files: Vec<RecentFileItem>,
}

impl Default for UniCraftConfig {
    fn default() -> Self {
        let mut load_on_startup = HashMap::new();
        load_on_startup.insert("MCAD".to_string(), true);
        load_on_startup.insert("ECAD".to_string(), true);
        load_on_startup.insert("SIM".to_string(), true);
        load_on_startup.insert("SolidCraft".to_string(), true);
        load_on_startup.insert("PCBCraft".to_string(), true);
        load_on_startup.insert("FieldCraft".to_string(), true);

        Self {
            first_launch: true,
            default_workspace: WorkspaceType::MCAD,
            active_workspace: WorkspaceType::MCAD,

            solidcraft_enabled: true,
            pcbcraft_enabled: true,
            fieldcraft_enabled: true,
            load_on_startup,

            appearance: AppearanceConfig::default(),
            background_grid: BackgroundGridConfig::default(),
            fonts: FontsTypographyConfig::default(),
            scale: InterfaceScaleConfig::default(),
            navigation: NavigationConfig::default(),
            ai_assistant: AiAssistantConfig::default(),
            projects: ProjectsFilesConfig::default(),
            telemetry: TelemetryConfig::default(),
            recent_files: Vec::new(),
        }
    }
}

impl UniCraftConfig {
    pub fn config_path() -> PathBuf {
        if let Some(config_dir) = std::env::var_os("UNICRAFT_CONFIG_DIR") {
            PathBuf::from(config_dir).join("unicraft_settings.json")
        } else if let Some(home) = std::env::var_os("HOME") {
            PathBuf::from(home)
                .join(".config")
                .join("unicraft")
                .join("unicraft_settings.json")
        } else {
            PathBuf::from("unicraft_settings.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|content| serde_json::from_str::<Self>(&content).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)
    }

    pub fn is_workspace_enabled(&self, workspace: WorkspaceType) -> bool {
        match workspace {
            WorkspaceType::MCAD => self.solidcraft_enabled,
            WorkspaceType::ECAD => self.pcbcraft_enabled,
            WorkspaceType::SIM => self.fieldcraft_enabled,
            WorkspaceType::CAM | WorkspaceType::DATA | WorkspaceType::TREE => true,
        }
    }
}
