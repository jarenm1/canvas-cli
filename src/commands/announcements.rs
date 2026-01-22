use anyhow::Result;

use crate::client::CanvasClient;
use crate::models::{Announcement, Course};

pub async fn list_announcements(
    client: &CanvasClient,
    course_ids: Option<Vec<u64>>,
    pretty: bool,
) -> Result<()> {
    // If no course IDs provided, fetch all active courses first
    let context_codes: Vec<String> = if let Some(ids) = course_ids {
        ids.iter().map(|id| format!("course_{}", id)).collect()
    } else {
        let courses: Vec<Course> = client
            .get_with_params("/courses", &[("enrollment_state", "active")])
            .await?;
        courses
            .iter()
            .map(|c| format!("course_{}", c.id))
            .collect()
    };

    if context_codes.is_empty() {
        if pretty {
            println!("No courses found.");
        } else {
            println!("[]");
        }
        return Ok(());
    }

    // Build query params
    let params: Vec<(&str, &str)> = context_codes
        .iter()
        .map(|c| ("context_codes[]", c.as_str()))
        .collect();

    let announcements: Vec<Announcement> = client
        .get_with_params("/announcements", &params)
        .await?;

    if pretty {
        println!("Recent Announcements:");
        println!("{:-<70}", "");
        for announcement in &announcements {
            let posted = announcement
                .posted_at
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "?".to_string());
            let context = announcement.context_code.as_deref().unwrap_or("?");
            println!("[{}] {} ({})", posted, announcement.title, context);
            if let Some(msg) = &announcement.message {
                let preview = html_to_text(msg);
                let preview: String = preview.chars().take(100).collect();
                if !preview.is_empty() {
                    println!("    {}", preview);
                }
            }
        }
    } else {
        println!("{}", serde_json::to_string(&announcements)?);
    }

    Ok(())
}

fn html_to_text(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(c),
            _ => {}
        }
    }
    result.trim().to_string()
}
