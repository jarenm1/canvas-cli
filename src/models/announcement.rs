use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Announcement {
    pub id: u64,
    pub title: String,
    pub message: Option<String>,
    pub posted_at: Option<DateTime<Utc>>,
    pub delayed_post_at: Option<DateTime<Utc>>,
    pub context_code: Option<String>,
    pub user_name: Option<String>,
    pub read_state: Option<String>,
    pub html_url: Option<String>,
}
