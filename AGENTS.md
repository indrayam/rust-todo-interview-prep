# Agent notes

Small single-crate Rust CLI (`todo`). Edition 2021. No workspace, no database, no web server.

## Project layout

| Path | What it is |
| --- | --- |
| `Cargo.toml` | Binary crate `todo`. Runtime deps: `clap` (derive), `serde`, `serde_json`, `thiserror`. Dev-dep: `tempfile`. |
| `src/main.rs` | Entry point. Parses `Cli`, constructs `MemoryStore` or `FileStore`, calls `dispatch`. |
| `src/cli.rs` | `clap` types: global `--store memory\|file` and `--file <path>`, subcommands `add` / `list` / `done` / `remove`. |
| `src/model.rs` | Domain types: `TodoId` (newtype over `u64`), `Status` (`Pending` / `Done`), `Todo`. |
| `src/error.rs` | `Error`: `UnknownId`, plus `Io` and `Json` via `#[from]`. |
| `src/storage/mod.rs` | `TodoStore` trait and the unit tests that exercise both backends. |
| `src/storage/memory.rs` | `MemoryStore`: `Vec<Todo>` + monotonic `next_id`. |
| `src/storage/file.rs` | `FileStore`: same shape persisted as pretty JSON; missing file starts empty. |
| `README.md` | Human-facing overview and example usage. |
| `AGENTS.md` | This file. |
| `CLAUDE.md` | Pointer here. |

Seven files under `src/`. There is no `lib.rs`; tests live next to the modules they cover.

## Main types and trait

- `TodoId` — opaque id, assigned starting at 1, never reused after `remove`.
- `Status` — `Pending` or `Done` (JSON: `"pending"` / `"done"`).
- `Todo` — `{ id, title, status }`. Display: `  #1 [ ] title` or `  #1 [x] title`.
- `Error` — `UnknownId(TodoId)` is the domain error; I/O and JSON wrap std/serde.
- `TodoStore` — `add`, `list`, `mark_done`, `remove`. `dispatch` in `main.rs` is generic over this trait. Do not make command logic depend on `MemoryStore` or `FileStore` directly.

## Data flow

1. `main` → `run` → `Cli::parse()`.
2. `--store` selects the backend (`File` is default; path from `--file`, default `todos.json`).
3. `dispatch<S: TodoStore>` matches the subcommand and prints a one-line result (or `No todos.`).
4. File backend: `FileStore::open` loads JSON if the path exists; each mutating call `persist`s the whole document. Memory backend never touches disk; a new process starts empty.

Ids come from the CLI as `u64` and are wrapped with `TodoId::new` before hitting the trait.

## Verify

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CLI smoke (file backend, from a temp dir so you do not clobber a local `todos.json`):

```bash
cargo run --quiet -- add "buy milk"
cargo run --quiet -- add "write rust"
cargo run --quiet -- list
cargo run --quiet -- done 1
cargo run --quiet -- remove 2
cargo run --quiet -- list
```

Expected last list line: `  #1 [x] buy milk`.
