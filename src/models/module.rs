use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Module {
    pub id: u64,
    pub name: String,
    pub position: Option<u32>,
    pub unlock_at: Option<String>,
    pub require_sequential_progress: Option<bool>,
    pub publish_final_grade: Option<bool>,
    pub prerequisite_module_ids: Option<Vec<u64>>,
    pub state: Option<String>,
    pub completed_at: Option<String>,
    pub items_count: Option<u32>,
    pub items_url: Option<String>,
    pub items: Option<Vec<ModuleItem>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModuleItem {
    pub id: u64,
    pub module_id: u64,
    pub position: Option<u32>,
    pub title: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub content_id: Option<u64>,
    pub html_url: Option<String>,
    pub url: Option<String>,
    pub page_url: Option<String>,
    pub external_url: Option<String>,
    pub completion_requirement: Option<CompletionRequirement>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompletionRequirement {
    #[serde(rename = "type")]
    pub requirement_type: String,
    pub completed: Option<bool>,
    pub min_score: Option<f64>,
}
