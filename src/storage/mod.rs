//! Pluggable persistence. Core command handling talks only to [`TodoStore`].

mod file;
mod memory;

pub use file::FileStore;
pub use memory::MemoryStore;

use crate::error::Error;
use crate::model::{Todo, TodoId};

/// The operations every backend must support.
///
/// `add` / `mark_done` / `remove` mutate state; `list` is a snapshot. File-backed
/// implementations persist on each mutation.
pub trait TodoStore {
    fn add(&mut self, title: String) -> Result<Todo, Error>;
    fn list(&self) -> Result<Vec<Todo>, Error>;
    fn mark_done(&mut self, id: TodoId) -> Result<Todo, Error>;
    fn remove(&mut self, id: TodoId) -> Result<Todo, Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Status;

    /// Shared contract: both backends should behave the same for these operations.
    fn exercise_store<S: TodoStore>(store: &mut S) {
        let first = store.add("buy milk".into()).unwrap();
        let second = store.add("write rust".into()).unwrap();
        assert_eq!(first.id, TodoId::new(1));
        assert_eq!(second.id, TodoId::new(2));
        assert_eq!(first.status, Status::Pending);
        assert_eq!(first.title, "buy milk");

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0], first);
        assert_eq!(listed[1], second);

        let done = store.mark_done(first.id).unwrap();
        assert_eq!(done.status, Status::Done);
        assert_eq!(done.title, "buy milk");

        let remaining = store.list().unwrap();
        assert_eq!(remaining.len(), 2);
        assert_eq!(remaining[0].status, Status::Done);
        assert_eq!(remaining[1].status, Status::Pending);

        let removed = store.remove(second.id).unwrap();
        assert_eq!(removed.title, "write rust");

        let remaining = store.list().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, first.id);
        assert_eq!(remaining[0].status, Status::Done);
    }

    fn assert_unknown_id<S: TodoStore>(store: &mut S) {
        let err = store.mark_done(TodoId::new(99)).unwrap_err();
        assert!(matches!(err, Error::UnknownId(id) if id == TodoId::new(99)));

        let err = store.remove(TodoId::new(42)).unwrap_err();
        assert!(matches!(err, Error::UnknownId(id) if id == TodoId::new(42)));
    }

    #[test]
    fn memory_backend_matches_trait_contract() {
        let mut store = MemoryStore::new();
        exercise_store(&mut store);
    }

    #[test]
    fn memory_backend_unknown_id() {
        let mut store = MemoryStore::new();
        store.add("only one".into()).unwrap();
        assert_unknown_id(&mut store);
    }

    #[test]
    fn file_backend_matches_trait_contract() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("todos.json");
        let mut store = FileStore::open(&path).unwrap();
        exercise_store(&mut store);
    }

    #[test]
    fn file_backend_unknown_id() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("todos.json");
        let mut store = FileStore::open(&path).unwrap();
        store.add("only one".into()).unwrap();
        assert_unknown_id(&mut store);
    }

    #[test]
    fn file_backend_round_trips_through_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("todos.json");

        {
            let mut store = FileStore::open(&path).unwrap();
            store.add("persist me".into()).unwrap();
            store.add("and me".into()).unwrap();
            store.mark_done(TodoId::new(1)).unwrap();
        }

        assert!(path.exists());

        let store = FileStore::open(&path).unwrap();
        let todos = store.list().unwrap();
        assert_eq!(todos.len(), 2);
        assert_eq!(todos[0].title, "persist me");
        assert_eq!(todos[0].status, Status::Done);
        assert_eq!(todos[1].title, "and me");
        assert_eq!(todos[1].status, Status::Pending);
    }

    #[test]
    fn file_backend_opens_missing_file_as_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("does-not-exist-yet.json");
        let store = FileStore::open(&path).unwrap();
        assert!(store.list().unwrap().is_empty());
        assert!(!path.exists());
    }

    #[test]
    fn mark_done_on_already_done_item_is_idempotent() {
        let mut store = MemoryStore::new();
        let todo = store.add("twice".into()).unwrap();
        store.mark_done(todo.id).unwrap();
        let again = store.mark_done(todo.id).unwrap();
        assert_eq!(again.status, Status::Done);
    }
}
