
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low = 0,
    Medium = 1,
    High = 2,
}

impl Default for Priority {
    fn default() -> Self {
        Self::Medium
    }
}

impl Todo {
    pub fn new(title: String, description: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            description,
            completed: false,
            priority: Priority::Medium,
            tags: Vec::new(),
            created_at: Utc::now(),
            completed_at: None,
            due_date: None,
        }
    }

    pub fn mark_completed(&mut self) {
        self.completed = true;
        self.completed_at = Some(Utc::now());
    }

    pub fn is_overdue(&self) -> bool {
        if let Some(due_date) = self.due_date {
            !self.completed && due_date < Utc::now()
        } else {
            false
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TodoStore {
    pub todos: Vec<Todo>,
    pub version: u32,
}

impl TodoStore {
    pub fn new() -> Self {
        Self {
            todos: Vec::new(),
            version: 1,
        }
    }

    pub fn add(&mut self, todo: Todo) {
        self.todos.push(todo);
    }

    pub fn get(&self, id: &str) -> Option<&Todo> {
        self.todos.iter().find(|t| t.id.starts_with(id))
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Todo> {
        self.todos.iter_mut().find(|t| t.id.starts_with(id))
    }

    pub fn remove(&mut self, id: &str) -> Option<Todo> {
        if let Some(pos) = self.todos.iter().position(|t| t.id.starts_with(id)) {
            Some(self.todos.remove(pos))
        } else {
            None
        }
    }
}