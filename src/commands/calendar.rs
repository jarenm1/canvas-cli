use anyhow::Result;
use chrono::{Duration, Utc};

use crate::client::CanvasClient;
use crate::models::CalendarEvent;

pub async fn list_upcoming(client: &CanvasClient, days: u32, pretty: bool) -> Result<()> {
    let start = Utc::now();
    let end = start + Duration::days(days as i64);

    let start_str = start.format("%Y-%m-%d").to_string();
    let end_str = end.format("%Y-%m-%d").to_string();

    let events: Vec<CalendarEvent> = client
        .get_with_params(
            "/calendar_events",
            &[
                ("start_date", start_str.as_str()),
                ("end_date", end_str.as_str()),
                ("type", "event"),
            ],
        )
        .await?;

    // Also fetch assignments
    let assignments: Vec<CalendarEvent> = client
        .get_with_params(
            "/calendar_events",
            &[
                ("start_date", start_str.as_str()),
                ("end_date", end_str.as_str()),
                ("type", "assignment"),
            ],
        )
        .await?;

    if pretty {
        println!("Upcoming Events (next {} days):", days);
        println!("{:-<70}", "");

        if !events.is_empty() {
            println!("\nEvents:");
            for event in &events {
                let date = event
                    .start_at
                    .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "?".to_string());
                println!("  [{}] {}", date, event.title);
            }
        }

        if !assignments.is_empty() {
            println!("\nAssignments Due:");
            for event in &assignments {
                let date = event
                    .start_at
                    .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "?".to_string());
                let context = event.context_code.as_deref().unwrap_or("");
                println!("  [{}] {} ({})", date, event.title, context);
            }
        }

        if events.is_empty() && assignments.is_empty() {
            println!("No upcoming events or assignments.");
        }
    } else {
        let all: Vec<&CalendarEvent> = events.iter().chain(assignments.iter()).collect();
        println!("{}", serde_json::to_string(&all)?);
    }

    Ok(())
}
