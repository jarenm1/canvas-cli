use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct File {
    pub id: u64,
    pub display_name: String,
    pub filename: String,
    pub url: Option<String>,
    pub size: Option<u64>,
    pub content_type: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub folder_id: Option<u64>,
    pub locked: Option<bool>,
    pub hidden: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Folder {
    pub id: u64,
    pub name: String,
    pub full_name: Option<String>,
    pub parent_folder_id: Option<u64>,
    pub files_count: Option<u64>,
    pub folders_count: Option<u64>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}
