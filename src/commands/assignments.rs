use anyhow::Result;

use crate::client::CanvasClient;
use crate::models::Assignment;

pub async fn list_assignments(client: &CanvasClient, course_id: u64, pretty: bool) -> Result<()> {
    let assignments: Vec<Assignment> = client
        .get(&format!("/courses/{}/assignments", course_id))
        .await?;

    if pretty {
        println!("Assignments for Course {}:", course_id);
        println!("{:-<70}", "");
        for assignment in &assignments {
            let due = assignment
                .due_at
                .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_else(|| "No due date".to_string());
            let points = assignment
                .points_possible
                .map(|p| format!("{} pts", p))
                .unwrap_or_default();
            println!("[{}] {} | Due: {} | {}", assignment.id, assignment.name, due, points);
        }
    } else {
        println!("{}", serde_json::to_string(&assignments)?);
    }

    Ok(())
}

pub async fn get_assignment(
    client: &CanvasClient,
    course_id: u64,
    assignment_id: u64,
    pretty: bool,
) -> Result<()> {
    let assignment: Assignment = client
        .get(&format!("/courses/{}/assignments/{}", course_id, assignment_id))
        .await?;

    if pretty {
        println!("Assignment: {}", assignment.name);
        println!("ID: {}", assignment.id);
        if let Some(due) = &assignment.due_at {
            println!("Due: {}", due.format("%Y-%m-%d %H:%M UTC"));
        }
        if let Some(points) = assignment.points_possible {
            println!("Points: {}", points);
        }
        if let Some(types) = &assignment.submission_types {
            println!("Submission Types: {}", types.join(", "));
        }
        if let Some(desc) = &assignment.description {
            println!("\nDescription:\n{}", html_to_text(desc));
        }
    } else {
        println!("{}", serde_json::to_string(&assignment)?);
    }

    Ok(())
}

fn html_to_text(html: &str) -> String {
    // Simple HTML stripping - remove tags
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
