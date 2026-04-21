
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::{info, debug};

use crate::models::TodoStore;
use crate::error::Result;

pub struct Storage {
    path: PathBuf,
}

impl Storage {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    /// Load todos from file asynchronously
    pub async fn load(&self) -> Result<TodoStore> {
        debug!("Loading todos from: {:?}", self.path);

        // Create parent directory if it doesn't exist
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Read file or create empty store
        let content = match fs::read_to_string(&self.path).await {
            Ok(content) => {
                info!("Loaded existing todo file");
                content
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                info!("No existing todo file, creating new one");
                return Ok(TodoStore::new());
            }
            Err(e) => return Err(e.into()),
        };

        let store = serde_json::from_str(&content)?;
        Ok(store)
    }

    /// Save todos to file asynchronously
    pub async fn save(&self, store: &TodoStore) -> Result<()> {
        debug!("Saving todos to: {:?}", self.path);

        // Create parent directory if it doesn't exist
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).await?;
        }

        let content = serde_json::to_string_pretty(store)?;
        fs::write(&self.path, content).await?;

        info!("Saved {} todos", store.todos.len());
        Ok(())
    }

    /// Create a backup before modifying
    pub async fn backup(&self) -> Result<()> {
        let backup_path = self.path.with_extension("json.bak");
        if self.path.exists() {
            fs::copy(&self.path, backup_path).await?;
            info!("Backup created");
        }
        Ok(())
    }
}