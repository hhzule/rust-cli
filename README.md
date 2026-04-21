
## 🚀 Usage Examples

```bash
# Add a todo
todo add "Buy groceries" --priority high --due-in 3

# Add with tags
todo add "Finish project" --tags "work,urgent" --due-in 7

# List all todos
todo list

# List only high priority pending todos
todo list --priority high --pending

# List overdue todos
todo list --overdue

# Mark as complete
todo complete <id>

# Delete a todo
todo delete <id>

# View with debug logging
todo --debug list
```

Run benchmarks:
```bash
cargo bench
```

---
✅ **Async/Await**: How Tokio allows concurrent I/O operations
✅ **File I/O**: Reading/writing files without blocking
✅ **Error Handling**: Using `Result` types and `thiserror` crate
✅ **CLI Design**: Using `clap` for robust argument parsing
✅ **Data Persistence**: JSON serialization with `serde`
✅ **Logging**: Structured logging with `tracing`
✅ **Testing**: Async test patterns
✅ **Import/Export**: Export todos as CSV or JSON
✅ **Performance**: Benchmarking async operations

2. Extend with:
   - Search functionality
   - Statistics (completion rate)
   - Recurring todos
