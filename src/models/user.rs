use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub short_name: Option<String>,
    pub login_id: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub primary_email: Option<String>,
    pub time_zone: Option<String>,
    pub locale: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TodoItem {
    #[serde(rename = "type")]
    pub item_type: String,
    pub assignment: Option<TodoAssignment>,
    pub ignore: Option<String>,
    pub ignore_permanently: Option<String>,
    pub html_url: Option<String>,
    pub context_type: Option<String>,
    pub course_id: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TodoAssignment {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub points_possible: Option<f64>,
    pub course_id: Option<u64>,
}
