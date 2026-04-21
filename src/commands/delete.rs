
use clap::Args;
use tracing::info;

use crate::error::Result;
use crate::storage::Storage;

#[derive(Args, Debug)]
pub struct DeleteArgs {
    pub id: String,
}

pub async fn handle_delete(args: DeleteArgs, storage: &Storage) -> Result<()> {
    let mut store = storage.load().await?;

    if let Some(todo) = store.remove(&args.id) {
        storage.save(&store).await?;
        info!("Deleted todo: {}", todo.title);
        println!("🗑️  Deleted: {}", todo.title);
        Ok(())
    } else {
        Err(crate::error::TodoError::NotFound(args.id))
    }
}

