use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Course {
    pub id: u64,
    pub name: Option<String>,
    pub course_code: Option<String>,
    pub workflow_state: Option<String>,
    pub start_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
    pub enrollments: Option<Vec<Enrollment>>,
    pub total_students: Option<u64>,
    pub default_view: Option<String>,
    pub syllabus_body: Option<String>,
    pub time_zone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Enrollment {
    #[serde(rename = "type")]
    pub enrollment_type: String,
    pub role: Option<String>,
    pub enrollment_state: Option<String>,
    pub computed_current_score: Option<f64>,
    pub computed_final_score: Option<f64>,
    pub computed_current_grade: Option<String>,
    pub computed_final_grade: Option<String>,
}
