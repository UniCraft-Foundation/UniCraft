//! Shared AI Assistant Session & Continuous Conversation State.

use serde::{Deserialize, Serialize};
use unicraft_shared::WorkspaceType;
use web_time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System,
    ToolResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
    pub workspace_context: WorkspaceType,
    pub timestamp_secs: u64,
}

pub struct SharedAssistantSession {
    pub messages: Vec<ChatMessage>,
    #[allow(dead_code)]
    pub project_summary: String,
}

impl SharedAssistantSession {
    pub fn new() -> Self {
        let welcome_msg = ChatMessage {
            role: MessageRole::System,
            content: "Welcome to UniCraft Shared AI Assistant. I maintain context across SolidCraft (MCAD), PCBCraft (ECAD), and FieldCraft (SIMS). Ask me any cross-engineering design or simulation question!".to_string(),
            workspace_context: WorkspaceType::SolidCraft,
            timestamp_secs: SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        };

        Self {
            messages: vec![welcome_msg],
            project_summary: "Unified Engineering Project".to_string(),
        }
    }

    pub fn add_user_message(&mut self, text: String, current_workspace: WorkspaceType) {
        let msg = ChatMessage {
            role: MessageRole::User,
            content: text,
            workspace_context: current_workspace,
            timestamp_secs: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        };
        self.messages.push(msg);
    }

    pub fn add_assistant_response(&mut self, text: String, current_workspace: WorkspaceType) {
        let msg = ChatMessage {
            role: MessageRole::Assistant,
            content: text,
            workspace_context: current_workspace,
            timestamp_secs: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        };
        self.messages.push(msg);
    }
}
