use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: u64,
    pub title: String,
    pub start_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
    pub description: Option<String>,
    pub location_name: Option<String>,
    pub location_address: Option<String>,
    pub context_code: Option<String>,
    pub workflow_state: Option<String>,
    pub all_day: Option<bool>,
    pub html_url: Option<String>,
    #[serde(rename = "type")]
    pub event_type: Option<String>,
    // For assignment events
    pub assignment: Option<CalendarAssignment>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CalendarAssignment {
    pub id: u64,
    pub name: String,
    pub due_at: Option<DateTime<Utc>>,
    pub points_possible: Option<f64>,
}
