
use clap::Args;
use tracing::info;
use crate::error::Result;
use crate::storage::Storage;

#[derive(Args, Debug)]
pub struct CompleteArgs {
    pub id: String,
}

pub async fn handle_complete(args: CompleteArgs, storage: &Storage) -> Result<()> {
    let mut store = storage.load().await?;

      let title = if let Some(todo) = store.get_mut(&args.id) {
        todo.mark_completed();
        todo.title.clone() // extract what you need
    } else {
        return Err(crate::error::TodoError::NotFound(args.id));
    };

    // borrow ended here ✅
    storage.save(&store).await?;

    info!("Marked as complete");
    println!("✅ Completed: {}", title);

    Ok(())
}