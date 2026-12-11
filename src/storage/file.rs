use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::model::{Status, Todo, TodoId};
use crate::storage::TodoStore;

/// JSON document written to disk. `next_id` is the last id that was handed out.
#[derive(Debug, Default, Serialize, Deserialize)]
struct FileData {
    next_id: u64,
    todos: Vec<Todo>,
}

/// File-backed store. Each mutation rewrites the JSON file.
#[derive(Debug)]
pub struct FileStore {
    path: PathBuf,
    data: FileData,
}

impl FileStore {
    /// Open `path`, or start empty if the file does not exist yet.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref().to_path_buf();
        let data = if path.exists() {
            let contents = fs::read_to_string(&path)?;
            serde_json::from_str(&contents)?
        } else {
            FileData::default()
        };
        Ok(Self { path, data })
    }

    fn persist(&self) -> Result<(), Error> {
        let mut json = serde_json::to_string_pretty(&self.data)?;
        json.push('\n');
        fs::write(&self.path, json)?;
        Ok(())
    }

    fn allocate_id(&mut self) -> TodoId {
        self.data.next_id += 1;
        TodoId::new(self.data.next_id)
    }

    fn find_index(&self, id: TodoId) -> Result<usize, Error> {
        self.data
            .todos
            .iter()
            .position(|todo| todo.id == id)
            .ok_or(Error::UnknownId(id))
    }
}

impl TodoStore for FileStore {
    fn add(&mut self, title: String) -> Result<Todo, Error> {
        let todo = Todo::new(self.allocate_id(), title);
        self.data.todos.push(todo.clone());
        self.persist()?;
        Ok(todo)
    }

    fn list(&self) -> Result<Vec<Todo>, Error> {
        Ok(self.data.todos.clone())
    }

    fn mark_done(&mut self, id: TodoId) -> Result<Todo, Error> {
        let index = self.find_index(id)?;
        self.data.todos[index].status = Status::Done;
        self.persist()?;
        Ok(self.data.todos[index].clone())
    }

    fn remove(&mut self, id: TodoId) -> Result<Todo, Error> {
        let index = self.find_index(id)?;
        let removed = self.data.todos.remove(index);
        self.persist()?;
        Ok(removed)
    }
}
