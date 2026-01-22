use anyhow::Result;

use crate::client::CanvasClient;
use crate::models::Course;

pub async fn list_courses(client: &CanvasClient, pretty: bool) -> Result<()> {
    let courses: Vec<Course> = client
        .get_with_params("/courses", &[("enrollment_state", "active"), ("include[]", "total_students")])
        .await?;

    if pretty {
        println!("Enrolled Courses:");
        println!("{:-<60}", "");
        for course in &courses {
            let name = course.name.as_deref().unwrap_or("Unnamed Course");
            let code = course.course_code.as_deref().unwrap_or("");
            println!("[{}] {} ({})", course.id, name, code);
        }
    } else {
        println!("{}", serde_json::to_string(&courses)?);
    }

    Ok(())
}

pub async fn get_course(client: &CanvasClient, course_id: u64, pretty: bool) -> Result<()> {
    let course: Course = client
        .get_with_params(
            &format!("/courses/{}", course_id),
            &[("include[]", "total_students"), ("include[]", "syllabus_body")],
        )
        .await?;

    if pretty {
        let name = course.name.as_deref().unwrap_or("Unnamed Course");
        let code = course.course_code.as_deref().unwrap_or("N/A");
        println!("Course: {}", name);
        println!("Code: {}", code);
        println!("ID: {}", course.id);
        if let Some(state) = &course.workflow_state {
            println!("State: {}", state);
        }
        if let Some(students) = course.total_students {
            println!("Total Students: {}", students);
        }
        if let Some(start) = &course.start_at {
            println!("Start: {}", start);
        }
        if let Some(end) = &course.end_at {
            println!("End: {}", end);
        }
    } else {
        println!("{}", serde_json::to_string(&course)?);
    }

    Ok(())
}
