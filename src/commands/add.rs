

use clap::Args;
use chrono::Duration;
use tracing::info;

use crate::error::Result;
use crate::models::{Todo, Priority};
use crate::storage::Storage;

#[derive(Args, Debug)]
pub struct AddArgs {

    pub title: String,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(short, long, default_value = "medium")]
    pub priority: String,
    /// Tags for the todo (comma-separated)
    #[arg(short='l', long="tag")]
    pub tags: Option<String>,
    #[arg(short='u', long="due-in")]
    pub due_in: Option<i64>,
}

pub async fn handle_add(args: AddArgs, storage: &Storage) -> Result<()> {
    let priority = match args.priority.to_lowercase().as_str() {
        "low" => Priority::Low,
        "medium" => Priority::Medium,
        "high" => Priority::High,
        _ => return Err(crate::error::TodoError::InvalidInput(
            "Priority must be: low, medium, or high".to_string(),
        )),
    };

    let tags = args
        .tags
        .map(|t| t.split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_default();

    let mut todo = Todo::new(args.title.clone(), args.description);
    todo.priority = priority;
    todo.tags = tags;

    if let Some(days) = args.due_in {
        todo.due_date = Some(chrono::Utc::now() + Duration::days(days));
    }

    // Load, modify, and save
    let mut store = storage.load().await?;
    store.add(todo.clone());
    storage.save(&store).await?;

    info!("✅ Added todo: {} (ID: {})", todo.title, todo.id);
    println!("Added: {} (ID: {})", todo.title, todo.id);

    Ok(())
}