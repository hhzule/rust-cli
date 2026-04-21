

use clap::Args;
use tracing::info;

use crate::error::Result;
use crate::models::Priority;
use crate::storage::Storage;

#[derive(Args, Debug)]
pub struct ListArgs {
    /// Filter by priority
    #[arg(short, long)]
    pub priority: Option<String>,

    /// Show only completed todos
    #[arg(long)]
    pub completed: bool,

    /// Show only pending todos
    #[arg(long)]
    pub pending: bool,

    /// Show only overdue todos
    #[arg(long)]
    pub overdue: bool,

    /// Sort by field: title, priority, created, due
    #[arg(short, long, default_value = "priority")]
    pub sort: String,
}

pub async fn handle_list(args: ListArgs, storage: &Storage) -> Result<()> {
    let store = storage.load().await?;

    let mut todos = store.todos.clone();

    // Filter by status
    if args.completed {
        todos.retain(|t| t.completed);
    } else if args.pending {
        todos.retain(|t| !t.completed);
    }

    if args.overdue {
        todos.retain(|t| t.is_overdue());
    }

    // Filter by priority
    if let Some(priority_str) = args.priority {
        let priority = match priority_str.to_lowercase().as_str() {
            "low" => Priority::Low,
            "medium" => Priority::Medium,
            "high" => Priority::High,
            _ => return Err(crate::error::TodoError::InvalidInput(
                "Invalid priority".to_string(),
            )),
        };
        todos.retain(|t| t.priority == priority);
    }

    // Sort
    match args.sort.to_lowercase().as_str() {
        "title" => todos.sort_by(|a, b| a.title.cmp(&b.title)),
        "priority" => todos.sort_by(|a, b| b.priority.cmp(&a.priority)),
        "created" => todos.sort_by(|a, b| a.created_at.cmp(&b.created_at)),
        "due" => todos.sort_by(|a, b| {
            match (a.due_date, b.due_date) {
                (Some(a), Some(b)) => a.cmp(&b),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
        }),
        _ => {}
    }

    if todos.is_empty() {
        println!("No todos found");
        return Ok(());
    }

    // Display
    println!("{:<4} {:<40} {:<10} {:<10}", "ID", "Title", "Priority", "Status");
    println!("{}", "=".repeat(70));

    for todo in &todos {
        let status = if todo.completed { "✅" } else { "⏳" };
        let priority_str = format!("{:?}", todo.priority).to_lowercase();
        let id = &todo.id[..8];

        println!(
            "{:<4} {:<40} {:<10} {:<10}",
            id, todo.title, priority_str, status
        );
    }

    info!("Listed {} todos", todos.len());
    Ok(())
}