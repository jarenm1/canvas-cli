use anyhow::Result;

use crate::client::CanvasClient;
use crate::models::Submission;

pub async fn list_submissions(client: &CanvasClient, course_id: u64, pretty: bool) -> Result<()> {
    let submissions: Vec<Submission> = client
        .get_with_params(
            &format!("/courses/{}/students/submissions", course_id),
            &[
                ("student_ids[]", "self"),
                ("include[]", "assignment"),
                ("include[]", "submission_comments"),
            ],
        )
        .await?;

    if pretty {
        println!("Your Submissions for Course {}:", course_id);
        println!("{:-<70}", "");
        for sub in &submissions {
            let grade = sub.grade.as_deref().unwrap_or("Not graded");
            let score = sub
                .score
                .map(|s| format!("{}", s))
                .unwrap_or_else(|| "-".to_string());
            let state = sub.workflow_state.as_deref().unwrap_or("unknown");
            println!(
                "[Assignment {}] Grade: {} | Score: {} | State: {}",
                sub.assignment_id, grade, score, state
            );
        }
    } else {
        println!("{}", serde_json::to_string(&submissions)?);
    }

    Ok(())
}

pub async fn get_submission(
    client: &CanvasClient,
    course_id: u64,
    assignment_id: u64,
    pretty: bool,
) -> Result<()> {
    let submission: Submission = client
        .get_with_params(
            &format!(
                "/courses/{}/assignments/{}/submissions/self",
                course_id, assignment_id
            ),
            &[("include[]", "submission_comments")],
        )
        .await?;

    if pretty {
        println!("Submission for Assignment {}", assignment_id);
        println!("{:-<50}", "");
        println!("ID: {}", submission.id);
        if let Some(grade) = &submission.grade {
            println!("Grade: {}", grade);
        }
        if let Some(score) = submission.score {
            println!("Score: {}", score);
        }
        if let Some(state) = &submission.workflow_state {
            println!("State: {}", state);
        }
        if let Some(submitted) = &submission.submitted_at {
            println!("Submitted: {}", submitted);
        }
        if submission.late == Some(true) {
            println!("Late: Yes");
        }
        if submission.missing == Some(true) {
            println!("Missing: Yes");
        }
        if let Some(comments) = &submission.submission_comments {
            if !comments.is_empty() {
                println!("\nComments:");
                for comment in comments {
                    let author = comment.author_name.as_deref().unwrap_or("Unknown");
                    println!("  - {}: {}", author, comment.comment);
                }
            }
        }
    } else {
        println!("{}", serde_json::to_string(&submission)?);
    }

    Ok(())
}
