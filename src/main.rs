mod cli;
mod error;
mod model;
mod storage;

use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command, StoreKind};
use error::Error;
use model::TodoId;
use storage::{FileStore, MemoryStore, TodoStore};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Error> {
    let cli = Cli::parse();
    match cli.store {
        StoreKind::Memory => dispatch(&mut MemoryStore::new(), cli.command),
        StoreKind::File => dispatch(&mut FileStore::open(&cli.file)?, cli.command),
    }
}

fn dispatch<S: TodoStore>(store: &mut S, command: Command) -> Result<(), Error> {
    match command {
        Command::Add { title } => {
            let todo = store.add(title)?;
            println!("Added #{}: {}", todo.id, todo.title);
        }
        Command::List => {
            let todos = store.list()?;
            if todos.is_empty() {
                println!("No todos.");
            } else {
                for todo in todos {
                    println!("{todo}");
                }
            }
        }
        Command::Done { id } => {
            let todo = store.mark_done(TodoId::new(id))?;
            println!("Marked #{} as done: {}", todo.id, todo.title);
        }
        Command::Remove { id } => {
            let todo = store.remove(TodoId::new(id))?;
            println!("Removed #{}: {}", todo.id, todo.title);
        }
    }
    Ok(())
}
