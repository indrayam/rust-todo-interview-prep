use crate::error::Error;
use crate::model::{Status, Todo, TodoId};
use crate::storage::TodoStore;

/// Process-local store. Nothing is written to disk; state dies with the process.
#[derive(Debug, Default)]
pub struct MemoryStore {
    next_id: u64,
    todos: Vec<Todo>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn allocate_id(&mut self) -> TodoId {
        self.next_id += 1;
        TodoId::new(self.next_id)
    }

    fn find_index(&self, id: TodoId) -> Result<usize, Error> {
        self.todos
            .iter()
            .position(|todo| todo.id == id)
            .ok_or(Error::UnknownId(id))
    }
}

impl TodoStore for MemoryStore {
    fn add(&mut self, title: String) -> Result<Todo, Error> {
        let todo = Todo::new(self.allocate_id(), title);
        self.todos.push(todo.clone());
        Ok(todo)
    }

    fn list(&self) -> Result<Vec<Todo>, Error> {
        Ok(self.todos.clone())
    }

    fn mark_done(&mut self, id: TodoId) -> Result<Todo, Error> {
        let index = self.find_index(id)?;
        self.todos[index].status = Status::Done;
        Ok(self.todos[index].clone())
    }

    fn remove(&mut self, id: TodoId) -> Result<Todo, Error> {
        let index = self.find_index(id)?;
        Ok(self.todos.remove(index))
    }
}
