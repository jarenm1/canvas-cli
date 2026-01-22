use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Submission {
    pub id: u64,
    pub assignment_id: u64,
    pub user_id: Option<u64>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub score: Option<f64>,
    pub grade: Option<String>,
    pub attempt: Option<u32>,
    pub workflow_state: Option<String>,
    pub grade_matches_current_submission: Option<bool>,
    pub graded_at: Option<DateTime<Utc>>,
    pub late: Option<bool>,
    pub missing: Option<bool>,
    pub excused: Option<bool>,
    pub points_deducted: Option<f64>,
    pub submission_type: Option<String>,
    pub body: Option<String>,
    pub url: Option<String>,
    pub preview_url: Option<String>,
    pub submission_comments: Option<Vec<SubmissionComment>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubmissionComment {
    pub id: u64,
    pub author_id: Option<u64>,
    pub author_name: Option<String>,
    pub comment: String,
    pub created_at: Option<DateTime<Utc>>,
}
