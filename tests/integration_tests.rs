
use todo_cli::{Storage, Todo, TodoStore, Priority};
use tempfile::NamedTempFile;

#[tokio::test]
async fn test_save_and_load() {
    let file = NamedTempFile::new().unwrap();
    let storage = Storage::new(file.path());

    let mut store = TodoStore::new();
    let todo = Todo::new("Test todo".to_string(), None);
    store.add(todo.clone());

    storage.save(&store).await.unwrap();
    let loaded = storage.load().await.unwrap();

    assert_eq!(loaded.todos.len(), 1);
    assert_eq!(loaded.todos[0].title, "Test todo");
}

#[tokio::test]
async fn test_multiple_operations() {
    let file = NamedTempFile::new().unwrap();
    let storage = Storage::new(file.path());

    // Add todos
    let mut store = TodoStore::new();
    for i in 0..10 {
        let mut todo = Todo::new(format!("Todo {}", i), None);
        todo.priority = if i % 3 == 0 {
            Priority::High
        } else {
            Priority::Medium
        };
        store.add(todo);
    }

    storage.save(&store).await.unwrap();
    let loaded = storage.load().await.unwrap();

    assert_eq!(loaded.todos.len(), 10);

    // Filter high priority
    let high_priority: Vec<_> = loaded
        .todos
        .iter()
        .filter(|t| t.priority == Priority::High)
        .collect();
    assert_eq!(high_priority.len(), 4);
}

#[tokio::test]
async fn test_completion() {
    let file = NamedTempFile::new().unwrap();
    let storage = Storage::new(file.path());

    let mut store = TodoStore::new();
    let mut todo = Todo::new("Complete me".to_string(), None);
    let todo_id = todo.id.clone();
    store.add(todo);

    storage.save(&store).await.unwrap();

    let mut loaded = storage.load().await.unwrap();
    loaded.get_mut(&todo_id).unwrap().mark_completed();
    
    assert!(loaded.get(&todo_id).unwrap().completed);
}