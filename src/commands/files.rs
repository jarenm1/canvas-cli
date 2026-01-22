use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::client::CanvasClient;
use crate::models::File;

pub async fn list_files(client: &CanvasClient, course_id: u64, pretty: bool) -> Result<()> {
    let files: Vec<File> = client
        .get(&format!("/courses/{}/files", course_id))
        .await?;

    if pretty {
        println!("Files in Course {}:", course_id);
        println!("{:-<70}", "");
        for file in &files {
            let size = file
                .size
                .map(|s| format_size(s))
                .unwrap_or_else(|| "?".to_string());
            println!("[{}] {} ({})", file.id, file.display_name, size);
        }
    } else {
        println!("{}", serde_json::to_string(&files)?);
    }

    Ok(())
}

pub async fn get_file(client: &CanvasClient, file_id: u64, pretty: bool) -> Result<()> {
    let file: File = client.get(&format!("/files/{}", file_id)).await?;

    if pretty {
        println!("File: {}", file.display_name);
        println!("ID: {}", file.id);
        println!("Filename: {}", file.filename);
        if let Some(size) = file.size {
            println!("Size: {}", format_size(size));
        }
        if let Some(content_type) = &file.content_type {
            println!("Type: {}", content_type);
        }
        if let Some(url) = &file.url {
            println!("URL: {}", url);
        }
    } else {
        println!("{}", serde_json::to_string(&file)?);
    }

    Ok(())
}

pub async fn download_file(
    client: &CanvasClient,
    file_id: u64,
    output_path: Option<&str>,
) -> Result<()> {
    let file: File = client.get(&format!("/files/{}", file_id)).await?;

    let url = file
        .url
        .as_ref()
        .context("File does not have a download URL")?;

    let bytes: bytes::Bytes = client.download_file(url).await?;

    let filename = output_path.unwrap_or(&file.filename);
    let path = Path::new(filename);

    fs::write(path, &bytes).with_context(|| format!("Failed to write file to {:?}", path))?;

    println!("Downloaded: {} ({} bytes)", filename, bytes.len());

    Ok(())
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
