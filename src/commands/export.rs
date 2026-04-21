use clap::Args;
use std::path::PathBuf;
use crate::error::Result;
use crate::storage::Storage;



#[derive(Args)]
pub struct ExportArgs {
    /// Output file path (default: ./todos_export.json)
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Export format (json or csv)
    #[arg(short, long, default_value = "json")]
    pub format: String,

    /// Include completed todos
    #[arg(long)]
    pub include_completed: bool,

    /// Pretty print JSON (only for JSON format)
    #[arg(long)]
    pub pretty: bool,
}


pub async fn handle_export(args: ExportArgs, storage: &Storage) -> Result<()> {
    // Load the current todos
    let store = storage.load().await?;
    
    // Filter todos if needed
    let todos_to_export = if args.include_completed {
        store.todos.clone()
    } else {
        store.todos.iter()
            .filter(|todo| !todo.completed)
            .cloned()
            .collect()
    };
    
    // Determine output path
    let output_path = args.output.unwrap_or_else(|| {
        let mut path = PathBuf::from(".");
        path.push(format!("todos_export.{}", args.format));
        path
    });
    
    // Export based on format
    match args.format.to_lowercase().as_str() {
        "json" => export_json(&todos_to_export, &output_path, args.pretty).await?,
        "csv" => export_csv(&todos_to_export, &output_path).await?,
        _ => {
            return Err(crate::TodoError::InvalidInput(
                format!("Unsupported format: {}. Use 'json' or 'csv'", args.format)
            ));
        }
    }
    
    println!("✅ Successfully exported {} todos to: {:?}", 
             todos_to_export.len(), 
             output_path);
    
    Ok(())
}
async fn export_json(todos: &Vec<crate::models::Todo>, path: &PathBuf, pretty: bool) -> Result<()> {
    let json_string = if pretty {
        serde_json::to_string_pretty(todos)?
    } else {
        serde_json::to_string(todos)?
    };
    
    tokio::fs::write(path, json_string).await?;
    Ok(())
}
async fn export_csv(todos: &Vec<crate::models::Todo>, path: &PathBuf) -> Result<()> {
    let mut csv_content = String::from("id,title,description,completed,priority,created_at\n");
    
    for todo in todos {
        csv_content.push_str(&format!(
            "{},{},{},{},{},{:?}\n",
            todo.id,
            escape_csv(&todo.title),
            escape_csv(&todo.description.as_deref().unwrap_or("")),
            todo.completed,
            format!("{:?}", todo.priority),
            todo.created_at
        ));
    }
    
    tokio::fs::write(path, csv_content).await?;
    Ok(())
}

fn escape_csv(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}