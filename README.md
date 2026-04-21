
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

## 📚 What You've Learned

✅ **Async/Await**: How Tokio allows concurrent I/O operations
✅ **File I/O**: Reading/writing files without blocking
✅ **Error Handling**: Using `Result` types and `thiserror` crate
✅ **CLI Design**: Using `clap` for robust argument parsing
✅ **Data Persistence**: JSON serialization with `serde`
✅ **Logging**: Structured logging with `tracing`
✅ **Testing**: Async test patterns
✅ **Performance**: Benchmarking async operations

---

## 🎯 Why This Matters for Distributed Systems

- **Async Foundation**: All distributed systems use async I/O
- **Non-blocking Operations**: Essential for handling thousands of connections
- **Error Handling**: Production systems need robust error management
- **Data Persistence**: Understanding file systems is key for databases

---

## 📖 Next Steps

1. Run the complete project:
   ```bash
   cargo build --release
   ./target/release/todo --help
   ```

2. Extend with:
   - Search functionality
   - Statistics (completion rate)
   - Import/Export (CSV)
   - Recurring todos

3. Continue to **Day 2**: Message Passing & Actor Model

---

**Commit Message**: `feat: Day 1 - Async todo CLI with full persistence`
