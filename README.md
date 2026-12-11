# rust-todo-interview-prep

A small, idiomatic Rust to-do list CLI. It exists so someone can clone an unfamiliar but readable codebase and practice navigating it with an AI coding agent.

Commands are `add`, `list`, `done`, and `remove`. Storage is a `TodoStore` trait with two backends: in-memory (process-local) and a JSON file (`todos.json` by default). Core logic talks only to the trait.

## Layout

| File | Role |
| --- | --- |
| `src/main.rs` | Parse args, pick a backend, print results |
| `src/cli.rs` | `clap` derive types |
| `src/model.rs` | `Todo`, `TodoId`, `Status` |
| `src/error.rs` | `Error` (`thiserror`) |
| `src/storage/mod.rs` | `TodoStore` trait and shared tests |
| `src/storage/memory.rs` | In-memory backend |
| `src/storage/file.rs` | JSON file backend |

See `AGENTS.md` for a file-by-file walkthrough and how data flows from the CLI into storage.

Requires a recent stable Rust (1.85 or newer).

## Build, test, run

```bash
cargo build
cargo test
cargo run -- add "buy milk"
cargo run -- add "write rust"
cargo run -- list
cargo run -- done 1
cargo run -- remove 2
cargo run -- list
```

Use `--store memory` for a backend that does not persist. Use `--file path/to.json` to choose a different JSON file.

## Example

```text
$ cargo run --quiet -- add "buy milk"
Added #1: buy milk

$ cargo run --quiet -- add "write rust"
Added #2: write rust

$ cargo run --quiet -- list
  #1 [ ] buy milk
  #2 [ ] write rust

$ cargo run --quiet -- done 1
Marked #1 as done: buy milk

$ cargo run --quiet -- remove 2
Removed #2: write rust

$ cargo run --quiet -- list
  #1 [x] buy milk
```
