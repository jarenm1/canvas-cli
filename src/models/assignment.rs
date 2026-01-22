use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Assignment {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub lock_at: Option<DateTime<Utc>>,
    pub unlock_at: Option<DateTime<Utc>>,
    pub points_possible: Option<f64>,
    pub submission_types: Option<Vec<String>>,
    pub has_submitted_submissions: Option<bool>,
    pub course_id: Option<u64>,
    pub html_url: Option<String>,
    pub allowed_extensions: Option<Vec<String>>,
    pub assignment_group_id: Option<u64>,
    pub published: Option<bool>,
    pub workflow_state: Option<String>,
}
