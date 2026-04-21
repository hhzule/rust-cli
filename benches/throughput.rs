
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tempfile::NamedTempFile;
use todo_cli::{Storage, TodoStore, Todo};

fn bench_save_100_todos(c: &mut Criterion) {
    c.bench_function("save_100_todos", |b| {
        b.to_async(tokio::runtime::Runtime::new().unwrap()).iter(|| async {
            let file = NamedTempFile::new().unwrap();
            let storage = Storage::new(file.path());

            let mut store = TodoStore::new();
            for i in 0..100 {
                store.add(Todo::new(format!("Todo {}", i), None));
            }

            storage.save(&store).await.unwrap()
        });
    });
}

fn bench_load_100_todos(c: &mut Criterion) {
    c.bench_function("load_100_todos", |b| {
        b.to_async(tokio::runtime::Runtime::new().unwrap()).iter(|| async {
            let file = NamedTempFile::new().unwrap();
            let storage = Storage::new(file.path());

            let mut store = TodoStore::new();
            for i in 0..100 {
                store.add(Todo::new(format!("Todo {}", i), None));
            }
            storage.save(&store).await.unwrap();

            storage.load().await.unwrap()
        });
    });
}

criterion_group!(benches, bench_save_100_todos, bench_load_100_todos);
criterion_main!(benches);