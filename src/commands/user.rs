use anyhow::Result;

use crate::client::CanvasClient;
use crate::models::{TodoItem, User};

pub async fn get_profile(client: &CanvasClient, pretty: bool) -> Result<()> {
    let user: User = client.get("/users/self/profile").await?;

    if pretty {
        println!("Profile:");
        println!("{:-<40}", "");
        println!("Name: {}", user.name);
        if let Some(short) = &user.short_name {
            println!("Short Name: {}", short);
        }
        if let Some(email) = &user.primary_email {
            println!("Email: {}", email);
        }
        if let Some(login) = &user.login_id {
            println!("Login ID: {}", login);
        }
        if let Some(tz) = &user.time_zone {
            println!("Timezone: {}", tz);
        }
        if let Some(bio) = &user.bio {
            if !bio.is_empty() {
                println!("Bio: {}", bio);
            }
        }
    } else {
        println!("{}", serde_json::to_string(&user)?);
    }

    Ok(())
}

pub async fn list_todo(client: &CanvasClient, pretty: bool) -> Result<()> {
    let todos: Vec<TodoItem> = client.get("/users/self/todo").await?;

    if pretty {
        println!("Todo Items:");
        println!("{:-<70}", "");
        if todos.is_empty() {
            println!("No pending items!");
        }
        for todo in &todos {
            if let Some(assignment) = &todo.assignment {
                let due = assignment
                    .due_at
                    .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "No due date".to_string());
                let points = assignment
                    .points_possible
                    .map(|p| format!("{} pts", p))
                    .unwrap_or_default();
                println!("[{}] {} | Due: {} | {}", assignment.id, assignment.name, due, points);
            } else {
                println!("[{}] {}", todo.item_type, todo.html_url.as_deref().unwrap_or(""));
            }
        }
    } else {
        println!("{}", serde_json::to_string(&todos)?);
    }

    Ok(())
}
