mod client;
mod commands;
mod config;
mod models;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::io::{self, Write};

use client::CanvasClient;
use config::Config;

#[derive(Parser)]
#[command(name = "canvas-cli")]
#[command(about = "Canvas LMS CLI for students", long_about = None)]
struct Cli {
    /// Output in human-readable format instead of JSON
    #[arg(long, global = true)]
    pretty: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Configure API token and Canvas URL
    Config,

    /// List or view courses
    Courses {
        /// Course ID to view details
        id: Option<u64>,
    },

    /// List or view assignments
    Assignments {
        /// Assignment ID to view details
        id: Option<u64>,

        /// Course ID (required)
        #[arg(short, long)]
        course: u64,
    },

    /// View your submissions and grades
    Submissions {
        /// Course ID (required)
        #[arg(short, long)]
        course: u64,

        /// Assignment ID for specific submission
        #[arg(short, long)]
        assignment: Option<u64>,
    },

    /// List or download files
    Files {
        #[command(subcommand)]
        action: Option<FilesAction>,

        /// Course ID to list files
        #[arg(short, long)]
        course: Option<u64>,
    },

    /// List modules and items
    Modules {
        /// Module ID to view items
        id: Option<u64>,

        /// Course ID (required)
        #[arg(short, long)]
        course: u64,
    },

    /// List recent announcements
    Announcements {
        /// Filter to specific course IDs
        #[arg(short, long)]
        course: Option<Vec<u64>>,
    },

    /// View upcoming calendar events
    Calendar {
        /// Number of days to look ahead (default: 14)
        #[arg(short, long, default_value = "14")]
        days: u32,
    },

    /// View your todo items
    Todo,

    /// View your profile
    Profile,
}

#[derive(Subcommand)]
enum FilesAction {
    /// Download a file
    Download {
        /// File ID to download
        file_id: u64,

        /// Output filename (defaults to original filename)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Get file info
    Info {
        /// File ID
        file_id: u64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Config => {
            configure()?;
        }
        _ => {
            let config = Config::load()?;
            let client = CanvasClient::new(&config)?;
            run_command(&cli, &client).await?;
        }
    }

    Ok(())
}

async fn run_command(cli: &Cli, client: &CanvasClient) -> Result<()> {
    let pretty = cli.pretty;

    match &cli.command {
        Commands::Config => unreachable!(),

        Commands::Courses { id } => {
            if let Some(course_id) = id {
                commands::courses::get_course(client, *course_id, pretty).await?;
            } else {
                commands::courses::list_courses(client, pretty).await?;
            }
        }

        Commands::Assignments { id, course } => {
            if let Some(assignment_id) = id {
                commands::assignments::get_assignment(client, *course, *assignment_id, pretty)
                    .await?;
            } else {
                commands::assignments::list_assignments(client, *course, pretty).await?;
            }
        }

        Commands::Submissions { course, assignment } => {
            if let Some(assignment_id) = assignment {
                commands::submissions::get_submission(client, *course, *assignment_id, pretty)
                    .await?;
            } else {
                commands::submissions::list_submissions(client, *course, pretty).await?;
            }
        }

        Commands::Files { action, course } => match action {
            Some(FilesAction::Download { file_id, output }) => {
                commands::files::download_file(client, *file_id, output.as_deref()).await?;
            }
            Some(FilesAction::Info { file_id }) => {
                commands::files::get_file(client, *file_id, pretty).await?;
            }
            None => {
                if let Some(course_id) = course {
                    commands::files::list_files(client, *course_id, pretty).await?;
                } else {
                    anyhow::bail!("Course ID required. Use: canvas-cli files -c <course_id>");
                }
            }
        },

        Commands::Modules { id, course } => {
            if let Some(module_id) = id {
                commands::modules::get_module(client, *course, *module_id, pretty).await?;
            } else {
                commands::modules::list_modules(client, *course, pretty).await?;
            }
        }

        Commands::Announcements { course } => {
            commands::announcements::list_announcements(client, course.clone(), pretty).await?;
        }

        Commands::Calendar { days } => {
            commands::calendar::list_upcoming(client, *days, pretty).await?;
        }

        Commands::Todo => {
            commands::user::list_todo(client, pretty).await?;
        }

        Commands::Profile => {
            commands::user::get_profile(client, pretty).await?;
        }
    }

    Ok(())
}

fn configure() -> Result<()> {
    println!("Canvas CLI Configuration");
    println!("========================\n");

    print!("Canvas URL (e.g., https://canvas.university.edu): ");
    io::stdout().flush()?;
    let mut base_url = String::new();
    io::stdin().read_line(&mut base_url)?;
    let base_url = base_url.trim().to_string();

    println!("\nTo get an API token:");
    println!("1. Go to {}/profile/settings", base_url);
    println!("2. Click '+ New Access Token'");
    println!("3. Enter a purpose and expiration, then generate\n");

    print!("API Token: ");
    io::stdout().flush()?;
    let mut api_token = String::new();
    io::stdin().read_line(&mut api_token)?;
    let api_token = api_token.trim().to_string();

    let config = Config {
        base_url,
        api_token,
    };
    config.save()?;

    println!("\nConfiguration saved!");
    println!("Config location: {:?}", Config::config_path()?);

    Ok(())
}
