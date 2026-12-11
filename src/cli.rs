use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// A small to-do list with pluggable storage.
#[derive(Debug, Parser)]
#[command(name = "todo", version, about)]
pub struct Cli {
    /// Storage backend. `file` persists to JSON; `memory` lasts only for this process.
    #[arg(long, global = true, value_enum, default_value_t = StoreKind::File)]
    pub store: StoreKind,

    /// JSON file used when `--store file` (default: `todos.json` in the current directory).
    #[arg(long, global = true, default_value = "todos.json")]
    pub file: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StoreKind {
    Memory,
    File,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Add a new todo.
    Add {
        /// Title of the item (quote it if it contains spaces).
        title: String,
    },
    /// List all todos.
    List,
    /// Mark a todo as done.
    Done {
        /// Id printed by `list` / `add`.
        id: u64,
    },
    /// Delete a todo.
    Remove {
        /// Id printed by `list` / `add`.
        id: u64,
    },
}
