# Rust from basics to advanced: a 2026 tutorial built around rica

Dec 17, 2026 · exported from the [live Claude Doc](https://claude.ai/artifact/VJ5uvj4pkwLsYeXdUBsJo5); edits made there do not flow back here.

## How to use this tutorial

This tutorial takes you from Rust’s ownership model to async services, using the rica backend as the running example. It skips what every language has (loops, functions, scopes). It spends its time on what Rust does differently, and on the crates rica actually uses.

The rica backend is a Cargo workspace in `rica/service`. It has two crates: `foundation`, the reusable template core, and `rica`, the program that assembles it. It has 214 `.rs` files and about 18,500 lines. Edition 2024, resolver 3.

**Your existing models, translated.** Most of Rust maps onto something you already know. The column on the right is where the analogy breaks.

| You know | Rust’s version | Where it differs |
| --- | --- | --- |
| C++ RAII, `unique_ptr` | Ownership, `Box<T>`, `Drop` | The compiler checks every move and borrow. Use-after-move is a compile error, not undefined behaviour. |
| C++ `shared_ptr` | `Rc<T>` (one thread), `Arc<T>` (threads) | The type system stops you sending an `Rc` to another thread. |
| Java/C# interfaces | Traits | You can implement a trait for a type you did not write. No inheritance of data. |
| Java/C# generics | Generics + trait bounds | Monomorphized like C++ templates, but checked at definition like C#. |
| Exceptions | `Result<T, E>` and `?` | Errors are values in the signature. `panic!` exists, but only for bugs. |
| `null` | `Option<T>` | No null references. The compiler forces you to handle `None`. |
| C unions + tag, F#/ML variants | `enum` with data + `match` | Matches must be exhaustive. |
| Go goroutines | `async`/`await` on Tokio | Futures are lazy and need a runtime. The compiler checks thread-safety (`Send`, `Sync`). |
| C macros, C# source generators | `macro_rules!`, derive and proc macros | Hygienic and typed on token trees, not text. |
| Make, Maven, npm | Cargo | One tool for build, test, docs, bench, dependencies and workspaces. |

**How the parts run.** Parts 1 to 6 teach the language, each with a short example and a pointer into rica. Part 7 goes through rica’s 24 external crates one by one. Part 8 covers the advanced corners. Part 9 maps the wider 2026 ecosystem. Part 10 is an exercise path that ends with you reading and changing rica.

**Set up a scratch project** in this repo (`rusttrn`) and type the examples rather than reading them. Rust is learned through the compiler’s error messages, and they are very good.

## Part 1 — Foundations: the toolchain and ownership

Ownership is the one idea that makes Rust different: every value has exactly one owner, and the compiler tracks who may read or write it. Learn this part well; everything else builds on it.

### 1.1 The toolchain

| Tool | What it does | Command |
| --- | --- | --- |
| rustup | Installs and updates compilers; stable, beta, nightly | `rustup update`, `rustup component add clippy` |
| cargo | Build, run, test, docs, bench, publish | `cargo new demo`, `cargo run`, `cargo test` |
| clippy | Linter with 700+ lints, many teach idioms | `cargo clippy --all-targets -- -D warnings` |
| rustfmt | Formatter, configured in `rustfmt.toml` | `cargo fmt` |
| rust-analyzer | Language server for VS Code, Zed, Neovim, Helix, RustRover | installed by your editor |
| cargo doc | HTML docs from `///` comments, for your crate and its dependencies | `cargo doc --open` |

Rust ships a new stable release every 6 weeks. **Editions** (2015, 2018, 2021, 2024) are opt-in language revisions set per crate; crates of different editions link together. rica uses edition 2024 (`edition = "2024"` in `service/Cargo.toml`).

### 1.2 Variables, mutability, shadowing

```rust
let x = 5;          // immutable by default
let mut y = 5;      // opt in to mutation
y += 1;
let x = x * 2;      // shadowing: a new binding, may even change type
const MAX_LENGTH: usize = 256;   // compile-time constant (see foundation/src/password.rs)
```

Types are inferred locally but never across function signatures: parameters and return types are always written. This keeps signatures a reliable contract.

### 1.3 Ownership and moves

Three rules:

1. Each value has one owner.
2. Assigning or passing a value **moves** it; the old name is no longer usable.
3. When the owner goes out of scope, the value is dropped (memory freed, file closed, lock released).

```rust
let a = String::from("rica");
let b = a;              // move: a is now invalid
// println!("{a}");     // compile error: borrow of moved value
let c = b.clone();      // explicit deep copy
```

Small plain types (`i32`, `f64`, `bool`, `char`, `&T`) implement `Copy`, so assignment copies them instead. Think of `move` as C++ `std::move`, but enforced: you cannot touch the moved-from value.

### 1.4 Borrowing

Instead of moving, you lend a reference. The rule, checked at compile time:

- any number of shared references `&T` (read-only), **or**
- exactly one mutable reference `&mut T`,
- never both at the same time.

This rule removes data races and iterator invalidation in one stroke. rica’s functions take borrowed inputs when they only read them:

```rust
// foundation/src/token.rs: borrows the token, returns a new owned String
pub fn fingerprint(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
```

Rule of thumb for signatures: take `&str` and `&[T]` when reading, `&mut T` when changing in place, and `String` or `Vec<T>` by value when you keep it.

### 1.5 Lifetimes

A lifetime is the compiler’s name for “how long this reference is valid”. Most are inferred (lifetime elision). You write them when a function returns a reference and the compiler cannot tell which input it comes from:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

`'static` means “valid for the whole program”: string literals, and leaked or global data. rica’s `Script { name: &'static str, sql: &'static str }` (`foundation/src/module.rs`) holds SQL embedded in the binary with `include_str!`, so the references never expire.

### 1.6 Strings and slices

`String` is an owned, growable UTF-8 buffer; `&str` is a borrowed view into one (or into a literal). The same pair exists for arrays: `Vec<T>` and `&[T]`. Indexing a string by byte position is refused because UTF-8 characters vary in width; use `.chars()`, as `password.rs` does to count characters rather than bytes.

## Part 2 — Types, traits and smart pointers

Rust has no classes: data lives in `struct` and `enum`, behaviour lives in `impl` blocks and traits. rica’s whole plug-in design rests on one trait, `Module`, which is the best example to study.

### 2.1 Structs and impl blocks

```rust
#[derive(Debug, Clone, Serialize)]      // derive = generated trait impls
pub struct Task {
    pub id: u64,
    pub kind: String,
    pub state: &'static str,
    pub result: Option<Value>,
}

impl Task {
    pub fn is_running(&self) -> bool { self.state == "running" }   // &self = borrowed receiver
}
```

The receiver says what a method does with the value: `&self` reads, `&mut self` changes, `self` consumes. There are no constructors; by convention an associated function `fn new(...) -> Self` plays that role. Unit structs (`pub struct Git;`) carry no data and exist only to implement traits, which is how rica declares its modules.

### 2.2 Enums and pattern matching

Rust enums are tagged unions: each variant may carry its own data. `match` must cover every variant, so adding a variant makes the compiler list every place you forgot.

```rust
// foundation/src/error.rs (abridged)
pub enum Error {
    Invalid(String),
    Forbidden,
    NotFound(String),
    Keyed { error: Box<Error>, key: &'static str, params: serde_json::Value },
}

pub fn status(&self) -> StatusCode {
    match self {
        Error::Keyed { error, .. } => error.status(),   // recursion through the Box
        Error::Invalid(_) => StatusCode::BAD_REQUEST,
        Error::Forbidden => StatusCode::FORBIDDEN,
        Error::NotFound(_) => StatusCode::NOT_FOUND,
    }
}
```

Patterns also work in `if let`, `let ... else`, `while let` and function parameters. rica destructures in handler parameters: `PathParam(id): PathParam<u64>` unpacks a tuple struct in place. Range patterns appear in `correlation.rs`: `500.. => error!`, `400.. => warn!`.

### 2.3 Generics and trait bounds

Generics are compiled once per concrete type, like C++ templates, but the bounds are checked when the generic is written, not when it is used.

```rust
// foundation/src/tasks.rs
pub fn spawn<F>(kind: &str, work: F) -> u64
where
    F: Future<Output = Result<Value>> + Send + 'static,
```

Read the bound aloud: “any future that produces a `Result<Value>`, can move to another thread, and borrows nothing short-lived”. That one line is the whole contract of a background task.

### 2.4 Traits

A trait is an interface with optional default methods. You may implement your trait for any type, or any trait for your type (the “orphan rule” forbids only foreign trait for foreign type).

```rust
// foundation/src/module.rs
pub trait Module: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn schema(&self) -> &'static [Script] { &[] }        // default: no tables
    fn routes(&self) -> Router<AppState> { Router::new() }
    fn on_startup<'a>(&'a self, _state: &'a AppState) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

// rica/src/git/mod.rs
pub struct Git;
impl Module for Git {
    fn name(&self) -> &'static str { "git" }
    fn routes(&self) -> Router<AppState> { Router::new().route("/api/programs/{id}/git", get(git)) }
}
```

The standard traits you will meet everywhere: `Debug`, `Clone`, `Copy`, `PartialEq`/`Eq`, `Hash`, `Default`, `Display`, `From`/`Into`, `Iterator`, `Drop`, `Send`/`Sync`.

### 2.5 Static vs dynamic dispatch

| Form | Dispatch | Use when |
| --- | --- | --- |
| `fn f<T: Module>(m: T)` or `fn f(m: impl Module)` | Static, monomorphized, inlinable | One concrete type per call site |
| `Box<dyn Module>`, `&dyn Module` | Dynamic, through a vtable | A mixed collection, plug-ins, smaller binaries |

rica uses dynamic dispatch because the foundation must hold modules it has never heard of:

```rust
// rica/src/lib.rs
pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(programs::Programs), Box::new(specs::Specs), Box::new(red_thread::RedThread), Box::new(git::Git)]
}
```

Why `on_startup` returns a `BoxFuture` instead of being an `async fn`: since Rust 1.75 traits may have `async fn`, but such traits are not yet usable as `dyn Trait`. Boxing the future by hand keeps `Module` object-safe. The crate `async-trait` automates the same trick.

### 2.6 Smart pointers and interior mutability

| Type | Role | C++/Java analogue |
| --- | --- | --- |
| `Box<T>` | Single owner on the heap; recursive types, trait objects | `unique_ptr` |
| `Rc<T>` | Shared ownership, one thread | `shared_ptr` without atomics |
| `Arc<T>` | Shared ownership across threads | `shared_ptr` |
| `Cell<T>`, `RefCell<T>` | Mutate through `&`, checked at run time, one thread | `mutable` |
| `Mutex<T>`, `RwLock<T>` | Mutate through `&`, across threads | `synchronized`, `std::mutex` |
| `OnceLock<T>`, `LazyLock<T>` | Initialise once, thread-safe | static initialiser |
| `Cow<'a, T>` | Borrow when possible, clone when needed | copy-on-write |

rica’s `AppState` is cloned into every request handler, so its big parts sit behind `Arc` and cloning costs only a counter increment:

```rust
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,                 // already a cheap handle internally
    pub manifest: Arc<Manifest>,
    pub root: Arc<PathBuf>,
    pub data_dir: Arc<PathBuf>,
}
```

`password.rs` uses `OnceLock` to compute a decoy hash the first time it is needed and reuse it after. `tasks.rs` keeps a global `static TASKS: Mutex<Option<HashMap<u64, Task>>>` and an `AtomicU64` counter: a minimal, thread-safe in-memory registry with no external crate.

## Part 3 — Error handling

Rust has no exceptions: a function that can fail returns `Result<T, E>`, and `?` propagates the error to the caller. rica’s `foundation/src/error.rs` (138 lines) is a complete, production-grade example of the pattern.

### 3.1 Option, Result and `?`

```rust
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }

fn read_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    let n: u16 = s.trim().parse()?;   // on Err: convert with From and return early
    Ok(n)
}
```

`?` does two things: it returns early on `Err` (or `None`), and it converts the error with `From::from`. That conversion is what lets a handler returning `foundation::Result<T>` use `?` directly on a `sqlx` call.

The combinators you will read in rica every day:

| Method | Does | Seen in rica |
| --- | --- | --- |
| `map` / `map_err` | Transform the success / the error | `.map_err(\|e\| Error::Internal(format!("argon2: {e}")))` in `password.rs` |
| `and_then` | Chain a fallible step | header parsing in `correlation.rs` |
| `ok()` / `ok_or_else` | Convert between `Result` and `Option` | `get_task(id).map(Json).ok_or_else(...)` in `tasks.rs` |
| `unwrap_or_else` / `unwrap_or_default` | Fallback value | `EnvFilter::try_from_default_env().unwrap_or_else(...)` in `log.rs` |
| `is_ok_and` | Test and inspect in one step | `PasswordHash::new(hash).is_ok_and(...)` in `password.rs` |
| `unwrap` / `expect` | Panic on error | tests and true invariants only |

### 3.2 Panics are for bugs

`panic!`, `unwrap()` and out-of-bounds indexing abort the current thread. They signal a programming error, not a user error. rica logs panics with their correlation id (`log.rs` installs a panic hook) and wraps the router in `tower-http`’s `CatchPanicLayer`, so one bad request never takes the server down.

### 3.3 Library errors with `thiserror`

`thiserror` derives `std::error::Error` and `Display` from attributes. Use it when callers need to match on the kind of failure.

```rust
#[derive(Debug, thiserror::Error)]
pub enum StartupError {
    #[error(transparent)]
    Manifest(#[from] crate::manifest::ManifestError),     // #[from] generates From, so ? converts
    #[error("the database {file} does not open: {cause}")]
    Database { file: String, cause: sqlx::Error },
    #[error("cannot listen on {address}: {cause}")]
    Listen { address: String, cause: std::io::Error },
}
```

### 3.4 Converting foreign errors

A hand-written `From` impl decides how a dependency’s error maps to your domain. rica turns database errors into HTTP-meaningful ones in one place:

```rust
impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => Error::NotFound("item not found".into()),
            sqlx::Error::Database(ref d) if d.is_unique_violation() => Error::Conflict("this item already exists".into()),
            other => Error::Internal(format!("database: {other}")),
        }
    }
}
```

Note the **match guard** (`if d.is_unique_violation()`) and `ref d`, which borrows instead of moving out of `e`.

### 3.5 Errors that become HTTP responses

By implementing axum’s `IntoResponse`, `Error` can be returned straight from a handler. The user sees a code, a translatable key and a correlation id; internal detail goes only to the log.

```rust
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.status(), Json(self.body())).into_response()
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;   // default type parameter
```

The alias with a default `E` lets every module write `Result<Json<Task>>` while still allowing `Result<T, StartupError>` where needed.

### 3.6 Application errors: `anyhow` and friends

rica does not use them, but you will meet them often. `anyhow::Result<T>` holds any error plus a chain of context (`.context("reading manifest")?`). Choose by audience:

| Crate | Use for |
| --- | --- |
| `thiserror` | Libraries and APIs where callers match on variants (rica’s choice) |
| `anyhow` | CLIs and binaries where errors are only reported |
| `color-eyre` | `anyhow`-like, with coloured reports and span traces |
| `miette` | Compiler-style diagnostics pointing into source text |
| `snafu` | Large codebases wanting context selectors per module |

## Part 4 — Project structure: modules, crates, workspaces, Cargo

A **crate** is one compilation unit (a library or a binary); a **package** is a `Cargo.toml` that builds one or more crates; a **workspace** groups packages that share one lock file and one `target/` folder. rica is a two-package workspace.

### 4.1 Modules and visibility

Modules are declared, not discovered: `pub mod git;` in `lib.rs` loads `git.rs` or `git/mod.rs`. Visibility is private by default.

| Keyword | Visible to |
| --- | --- |
| (none) | The current module and its children |
| `pub(super)` | The parent module (rica uses it 185 times to keep helpers inside one feature folder) |
| `pub(crate)` | The whole crate, not its users |
| `pub` | Everyone, including other crates |

`pub use` re-exports a name so callers get a short path. `foundation/src/lib.rs` re-exports `Error`, `Result`, `Module`, `AppState` and the extractors, so a module writes `use foundation::{AppState, Error, Module, Result};`.

rica’s layout rule (CORE-24) maps well onto Rust: one folder per feature, `mod.rs` for shared types, one file per role. See `rica/src/git/`: `mod.rs` holds routes and the report, `launch.rs`, `push.rs`, `levels.rs` each hold one gesture.

### 4.2 The workspace manifest

```toml
# service/Cargo.toml
[workspace]
resolver = "3"                       # the 2024-edition feature resolver
members = ["foundation", "rica"]

[workspace.package]
edition = "2024"

[workspace.dependencies]             # versions decided once, here
axum = "0.8"
sqlx = { version = "0.8", default-features = false, features = ["runtime-tokio", "sqlite", "derive"] }
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }
foundation = { path = "foundation" }

[profile.dev.package.argon2]         # optimise one slow dependency even in debug builds
opt-level = 3
```

Each member then writes `axum.workspace = true` and `edition.workspace = true`. Versions are SemVer ranges: `"0.8"` means `>=0.8.0, <0.9.0`; `Cargo.lock` pins the exact versions and should be committed for binaries.

### 4.3 Features

Features are compile-time switches that add optional code and dependencies. Two habits in rica are worth copying:

- `default-features = false`, then list only what you use. `sqlx` builds only the SQLite driver; `chrono` drops its time-zone database.
- Pick pure-Rust TLS: `reqwest` with `rustls-tls` needs no system OpenSSL, so the binary cross-compiles and ships alone.

Features are additive across the dependency graph: if any crate turns one on, everyone gets it.

### 4.4 Dependencies by role

| Section | Compiled into | rica examples |
| --- | --- | --- |
| `[dependencies]` | The library or binary | `axum`, `sqlx`, `tokio` |
| `[dev-dependencies]` | Tests, examples, benches only | `tempfile`, `tower`, `http-body-util` |
| `[build-dependencies]` | `build.rs` scripts | none in rica |

### 4.5 Tests

Three places, all run by `cargo test`:

- **Unit tests**: a `#[cfg(test)] mod tests` block inside the source file; can test private items. rica has these in `trace_id.rs`, `red_thread/pattern.rs` and others.
- **Integration tests**: each file in `tests/` is its own crate and sees only the public API. A folder like `tests/specs/main.rs` groups many files into one test binary; `tests/common/mod.rs` holds shared helpers.
- **Doc tests**: code blocks in `///` comments are compiled and run.

A typical rica integration test drives the real router in memory, without a socket:

```rust
#[tokio::test]
async fn health_answers_with_the_manifest_and_a_correlation() {
    let folder = tempfile::tempdir().unwrap();          // deleted on drop
    let (_, app) = start(folder.path()).await;
    let (status, id, body) = get_with(&app, "/api/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["database"], "ok");
}
```

`foundation/tests/file_size.rs` is a neat trick: a test that fails when any source file passes 300 lines, so an architecture rule is enforced by `cargo test`.

### 4.6 Everyday Cargo commands

| Command | Purpose |
| --- | --- |
| `cargo check` | Type-check without code generation; the fastest loop |
| `cargo test -p foundation health` | One package, tests whose name contains `health` |
| `cargo tree -i tokio` | Who pulls in a dependency |
| `cargo update -p sqlx` | Move one dependency within its range |
| `cargo add serde --features derive` | Edit `Cargo.toml` from the command line |
| `cargo build --release` | Optimised build in `target/release` |
| `cargo install cargo-nextest cargo-deny cargo-machete` | Faster test runner, licence and advisory checks, unused-dependency finder |

## Part 5 — Iterators, closures, collections and strings

Iterator chains are idiomatic Rust and compile to the same machine code as a hand-written loop (“zero-cost abstraction”). If you know LINQ, Java streams or Python generators, you know the shape; the difference is that the borrow checker tracks what each closure captures.

### 5.1 Closures and how they capture

| Trait | The closure | Can be called |
| --- | --- | --- |
| `Fn` | Reads its captures | Many times, concurrently |
| `FnMut` | Mutates its captures | Many times, one at a time |
| `FnOnce` | Consumes its captures | Once |

`move |...|` forces captures to be taken by value, which is required when the closure outlives the current function (a spawned thread or task). rica’s `tasks::with` takes an `impl FnOnce(&mut HashMap<u64, Task>) -> R`, the classic way to lend locked data to caller code without exposing the lock.

### 5.2 Iterator chains from rica

```rust
// run.rs: collect module names, then find a duplicate with a sliding window
let mut names: Vec<&str> = modules.iter().map(|m| m.name()).collect();
names.sort_unstable();
if let Some(d) = names.windows(2).find(|p| p[0] == p[1]) { /* declared twice */ }

// tasks.rs: ids of finished tasks
let finished: Vec<u64> = all.values().filter(|t| t.state != "running").map(|t| t.id).collect();

// correlation.rs: validate an id without allocating
s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
```

Three ways to iterate a collection: `iter()` borrows (`&T`), `iter_mut()` borrows mutably (`&mut T`), `into_iter()` consumes it (`T`). Adapters (`map`, `filter`, `enumerate`, `zip`, `chain`, `take`, `skip`, `flat_map`, `windows`, `chunks`) are lazy; nothing runs until a consumer (`collect`, `sum`, `find`, `any`, `all`, `for`, `fold`) pulls values. `collect` decides its output type from the annotation: `Vec`, `HashMap`, `String`, even `Result<Vec<T>, E>`, which stops at the first error.

### 5.3 Collections

| Type | Like | Notes |
| --- | --- | --- |
| `Vec<T>` | `std::vector`, `ArrayList` | The default choice |
| `VecDeque<T>` | `deque` | Ring buffer, push and pop at both ends |
| `HashMap<K, V>` | `unordered_map`, `HashMap` | DoS-resistant SipHash by default; `foldhash` or `ahash` for speed |
| `BTreeMap<K, V>` | `std::map`, `TreeMap` | Sorted keys, ordered iteration |
| `HashSet<T>`, `BTreeSet<T>` | sets |  |
| `BinaryHeap<T>` | priority queue | Max-heap |

The **entry API** avoids double lookups: `*counts.entry(word).or_insert(0) += 1;`. rica’s `guard.get_or_insert_with(HashMap::new)` is the same idea on an `Option`.

Useful crates on top: `indexmap` (a hash map that keeps insertion order), `smallvec` and `arrayvec` (small vectors on the stack), `dashmap` (concurrent map), `itertools` (extra adapters like `sorted_by`, `group_by`, `join`).

### 5.4 Strings and formatting

`format!`, `println!`, `write!` and `tracing` macros share one syntax with inline captures: `format!("the password must have at least {min_length} characters")`. `{:?}` prints `Debug`, `{:#?}` pretty-prints it, `{x:>8.2}` aligns and rounds. Converting: `s.to_owned()` or `String::from(s)` for `&str` to `String`, `&s` or `s.as_str()` back. `Path`/`PathBuf` and `OsStr`/`OsString` exist because file names on Linux and Windows are not guaranteed UTF-8; rica’s `AppState` stores paths as `Arc<PathBuf>` for that reason.

## Part 6 — Concurrency and async

Rust’s promise here is “fearless concurrency”: a data race is a compile error. Two marker traits do the work, and async on Tokio is how servers like rica handle many requests on a few threads.

### 6.1 Send and Sync

- `Send`: a value may be **moved** to another thread.
- `Sync`: a value may be **shared** (`&T`) between threads.

The compiler derives both automatically from a type’s fields. `Rc` and `RefCell` are neither, so a closure capturing them cannot be passed to `thread::spawn` or `tokio::spawn`. That is why rica’s `Module` trait requires `Send + Sync + 'static`: modules are shared by every request thread for the program’s life.

### 6.2 Threads, locks, channels, atomics

```rust
use std::{sync::{Arc, Mutex, mpsc}, thread};

let counter = Arc::new(Mutex::new(0));
let handles: Vec<_> = (0..4).map(|_| {
    let c = Arc::clone(&counter);
    thread::spawn(move || *c.lock().unwrap() += 1)
}).collect();
for h in handles { h.join().unwrap(); }

let (tx, rx) = mpsc::channel();
thread::spawn(move || tx.send("done").unwrap());
println!("{}", rx.recv().unwrap());
```

`Mutex<T>` owns the data it protects; you cannot touch the data without the guard, and the guard unlocks on drop. `thread::scope` lets threads borrow from the stack safely. For data parallelism over collections, use `rayon`: change `.iter()` to `.par_iter()`. Better channels than `std::mpsc` come from `crossbeam-channel` and `flume`; better locks from `parking_lot`.

rica’s `tasks.rs` recovers from a poisoned lock (a thread panicked while holding it) instead of panicking in turn: `TASKS.lock().unwrap_or_else(|e| e.into_inner())`.

### 6.3 async/await

An `async fn` returns a `Future`, a state machine that does nothing until polled. A **runtime** polls futures and wakes them when I/O is ready. Tokio is the de facto standard; rica enables it with `#[tokio::main]` on `main` and `#[tokio::test]` on tests.

Key differences from C#, JavaScript or Python async:

- Futures are lazy: forgetting `.await` means the work never runs (the compiler warns).
- Dropping a future cancels it at its next `.await` point.
- A future that holds a `!Send` value across an `.await` cannot be spawned on a multi-threaded runtime.
- Never block a runtime thread: CPU-heavy or blocking calls go to `spawn_blocking`.

### 6.4 Tokio patterns, all in rica

| Pattern | Code in rica | Where |
| --- | --- | --- |
| Fire-and-forget task | `tokio::spawn(async move { let outcome = work.await; ... })` | `foundation/src/tasks.rs` |
| Offload blocking work | `tokio::task::spawn_blocking(move \|\| launch::launch(&root, &m, &base, &branch)).await` | `rica/src/git/launch.rs` |
| Slow crypto off the async threads | Argon2 hashing is “slow on purpose: call it in `spawn_blocking`” | `foundation/src/password.rs` |
| Timeout | `tokio::time::timeout(timeout, child.wait_with_output()).await` | `foundation/src/llm/claude_code.rs` |
| Child process with async pipes | `tokio::process::Command::new(...).stdin(Stdio::piped()).kill_on_drop(true).spawn()` | same file |
| Race two futures | `tokio::select! { () = ctrl_c => {}, () = terminate => {} }` | `shutdown_signal` in `run.rs` |
| Graceful shutdown | `axum::serve(listener, app).with_graceful_shutdown(shutdown_signal())` | `run.rs` |
| Per-request context | `tokio::task_local! { static CORRELATION: String; }` then `CORRELATION.scope(id, fut)` | `correlation.rs` |

The task-local deserves a second look. It gives every request its own correlation id, readable anywhere down the call stack with `correlation::current()`, without threading a parameter through every function. It is the async equivalent of a thread-local, which would be wrong here because a task can move between threads at every `.await`.

### 6.5 Async traits and `BoxFuture`

```rust
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait Llm: Send + Sync {
    fn ask<'a>(&'a self, prompt: &'a str, schema: &'a Value) -> BoxFuture<'a, Result<Value>>;
}
```

`Pin` guarantees the future will not move in memory, which self-referential state machines need. The lifetime `'a` ties the future to the borrowed `self`, `prompt` and `schema`. Each provider (`openai.rs`, `claude_code.rs`) implements `ask` with `Box::pin(async move { ... })`, and `llm::active` returns a `Box<dyn Llm>` chosen at run time from `llm.toml`. Plain `async fn` in traits (stable since 1.75) is simpler when you do not need `dyn`.

### 6.6 Beyond rica’s needs

`tokio::sync` has async-aware `Mutex`, `RwLock`, `Semaphore`, `Notify`, and channels (`mpsc`, `oneshot`, `broadcast`, `watch`). `JoinSet` manages a group of tasks; `tokio-util`’s `CancellationToken` propagates cancellation. Use `std::sync::Mutex` (as rica does) when the lock is never held across an `.await`; use `tokio::sync::Mutex` only when it must be. Streams (async iterators) come from `futures` and `tokio-stream`.

## Part 7 — The rica backend crates, one by one

rica’s backend stands on 24 external crates in six groups: the async runtime, the web stack, the database, serialization, observability, and security. Each entry below says what the crate does, how rica uses it, and where to read the code. Versions are those declared in `service/Cargo.toml`; run `cargo outdated` (from `cargo-outdated`) to see newer releases.

**One request through rica's crates, from socket to database**

```mermaid
flowchart TD
    browser["Browser (React UI)<br/>HTTP request, optional x-correlation-id header"]
    serve["axum::serve on a tokio TcpListener<br/>tokio: runtime, sockets, signals, graceful shutdown"]
    corr["Correlation middleware<br/>uuid v4 id, tracing span, tokio task_local"]
    panic["CatchPanicLayer<br/>tower-http: a panic becomes a 500 with the correlation id"]
    router["axum Router and extractors<br/>SignedIn (sha2, hex), PathParam and Body (serde, serde_json)"]
    handler["Module handler: programs, specs, red_thread, git<br/>your code; returns Result of Json or Error"]
    logs["tracing-subscriber<br/>EnvFilter, console and JSON layers<br/>tracing-appender: one file per day"]
    error["Error into a response<br/>thiserror enum, IntoResponse<br/>status + JSON code, key, correlation"]
    sqlx["sqlx: SQLite pool<br/>WAL, transactions"]
    reqwest["reqwest: LLM call<br/>OpenAI-compatible API"]
    process["tokio::process<br/>claude CLI, git, timeout"]
    argon2["argon2 off-thread<br/>via spawn_blocking"]

    browser --> serve --> corr --> panic --> router --> handler
    corr -. logs .-> logs
    handler -- Err --> error
    handler --> sqlx
    handler --> reqwest
    handler --> process
    handler --> argon2

    style handler stroke-width:2px
```

A request passes four layers of library code before it reaches a module handler, which is the only part rica writes per feature; the handler then reaches out to the database, an LLM, a child process or a slow hash.

### 7.1 Overview

| Crate | Version | Group | One-line role in rica |
| --- | --- | --- | --- |
| `tokio` | 1.53 | Runtime | Async runtime: tasks, timers, processes, signals, sockets |
| `axum` | 0.8 | Web | HTTP router, extractors, handlers |
| `tower` | 0.5 | Web | The `Service` abstraction; `oneshot` in tests |
| `tower-http` | 0.6 | Web | Ready-made middleware; rica uses `CatchPanicLayer` |
| `http-body-util` | 0.1 | Web (tests) | Collect a response body into bytes |
| `reqwest` | 0.12 | Web client | Calls OpenAI-compatible LLM servers |
| `sqlx` | 0.8 | Database | Async SQLite pool, queries, transactions, row mapping |
| `serde` | 1 | Serialization | Derive serialize/deserialize for any format |
| `serde_json` | 1 | Serialization | JSON bodies, the dynamic `Value` type |
| `toml` | 0.8 | Serialization | Reads `program.toml`, `llm.toml`, language files |
| `thiserror` | 2 | Errors | Derives `Error` for `Error` and `StartupError` |
| `tracing` | 0.1 | Observability | Structured logs and spans |
| `tracing-subscriber` | 0.3 | Observability | Filters, console and JSON output |
| `tracing-appender` | 0.2 | Observability | Daily rolling log files, non-blocking writer |
| `uuid` | 1 | Utilities | Correlation ids (`v4`) |
| `chrono` | 0.4 | Utilities | UTC timestamps in RFC 3339 |
| `dirs` | 6 | Utilities | The OS data folder (`~/.local/share`, `%APPDATA%`) |
| `tempfile` | 3 | Utilities (tests) | Throw-away folders and databases |
| `argon2` | 0.5.3 | Security | Password hashing (Argon2id) |
| `rand_core` | 0.6 | Security | `OsRng`, the OS’s secure random source |
| `sha2` | 0.10 | Security | SHA-256 fingerprints of tokens |
| `hex` | 0.4 | Security | Bytes to hex text |
| `base64ct` | 1.8 | Security | Constant-time Base64 for tokens |
| `rpassword` | 7 | Security | Read a password from the terminal without echo |

### 7.2 Runtime: `tokio`

Tokio provides the scheduler that runs futures on a thread pool, plus async versions of the OS: `net`, `fs`, `process`, `time`, `signal`, `sync`. rica enables only the features it uses (`rt-multi-thread`, `macros`, `net`, `signal`, `time`, `process`, `io-util`). Part 6 walks through every Tokio pattern in rica. Read `foundation/src/run.rs` and `foundation/src/llm/claude_code.rs`.

### 7.3 Web: `axum`, `tower`, `tower-http`, `http-body-util`

**axum** maps routes to async functions. Its central idea is the **extractor**: each handler parameter implements `FromRequest` or `FromRequestParts`, and axum builds it from the request before calling you. Anything that implements `IntoResponse` can be returned.

```rust
// a handler: three extractors in, a Result out
async fn task(_s: SignedIn, PathParam(id): PathParam<u64>, State(_): State<AppState>) -> Result<Json<Task>> { ... }

// the router, layers applied inside-out
Router::new()
    .route("/api/health", get(health::health))
    .merge(auth::routes())
    .with_state(state)
    .layer(CatchPanicLayer::custom(panic_response))
    .layer(middleware::from_fn(correlation::middleware))
```

rica writes its own extractors to control error shape: `PathParam<T>` and `Body<T>` wrap axum’s `Path` and `Json` but return rica’s `Error` on bad input (`foundation/src/extract.rs`). `SignedIn` is an extractor that checks the bearer token, so authentication is just a parameter (`foundation/src/auth.rs`). That is the axum way: cross-cutting concerns become types.

**tower** defines `Service`, an async function from request to response, and `Layer`, which wraps one service in another. axum routers are tower services, so any tower middleware plugs in. rica’s tests call `app.clone().oneshot(request)` from `tower::ServiceExt` to run a request in memory with no TCP socket.

**tower-http** is a shelf of HTTP middleware: `CatchPanicLayer` (used by rica), plus `TraceLayer`, `CorsLayer`, `CompressionLayer`, `TimeoutLayer`, `ServeDir`. **http-body-util** turns a streamed body into bytes: `resp.into_body().collect().await?.to_bytes()`.

### 7.4 HTTP client: `reqwest`

The standard async HTTP client, built on `hyper`. rica uses it to call a local LLM through the OpenAI chat API (`foundation/src/llm/openai.rs`):

```rust
let client = reqwest::Client::builder().timeout(self.timeout).build()?;
let response = client.post(chat_url(&self.url)).json(&body).bearer_auth(key).send().await?;
let text = response.text().await?;
```

Features `json` (serde integration) and `rustls-tls` (pure-Rust TLS, no OpenSSL). In a long-lived service, build one `Client` and reuse it: it holds a connection pool.

### 7.5 Database: `sqlx`

sqlx is async SQL without an ORM: you write SQL, it maps rows to structs. It supports SQLite, PostgreSQL and MySQL. rica opens a pooled SQLite database in WAL mode (`foundation/src/db.rs`):

```rust
let options = SqliteConnectOptions::new()
    .filename(file).create_if_missing(true)
    .journal_mode(SqliteJournalMode::Wal)
    .foreign_keys(true)
    .busy_timeout(Duration::from_secs(5));
SqlitePoolOptions::new().max_connections(8).connect_with(options).await
```

Queries, mapping and transactions:

```rust
#[derive(Serialize, sqlx::FromRow)]
struct Language { code: String, name: String }

let langs: Vec<Language> = sqlx::query_as("SELECT code, name FROM language ORDER BY code").fetch_all(&state.db).await?;
let repo: String = sqlx::query_scalar("SELECT repo_path FROM program WHERE id = ?").bind(program_id).fetch_one(&state.db).await?;

let mut tx = db.begin().await?;      // rolls back on drop unless you call tx.commit().await?
```

sqlx also offers `query!` and `query_as!` macros that check SQL against a real database at compile time. rica uses the runtime functions, which keeps the build independent of a database. Alternatives: `diesel` (synchronous, strongly typed query builder), `sea-orm` (async ORM on top of sqlx), `rusqlite` (synchronous SQLite, minimal), `tokio-postgres`.

### 7.6 Serialization: `serde`, `serde_json`, `toml`

serde separates **data model** from **format**: you derive `Serialize`/`Deserialize` once, and dozens of format crates (JSON, TOML, YAML, MessagePack, CBOR, bincode) use it. Attributes control the mapping; rica uses `#[serde(default)]` for optional manifest keys and `#[serde(deny_unknown_fields)]` to reject typos in `program.toml`. Others to know: `rename_all = "camelCase"`, `skip_serializing_if = "Option::is_none"`, `tag = "type"` for enums, `flatten`.

```rust
let m: Manifest = toml::from_str(text)?;                      // manifest.rs
let body = serde_json::json!({ "messages": [{ "role": "user", "content": prompt }] });
let reply: serde_json::Value = serde_json::from_str(&text)?;
let content = reply["choices"][0]["message"]["content"].as_str();   // dynamic access, None if absent
```

Use typed structs where the shape is known and `serde_json::Value` where it is not, as rica does with LLM replies.

### 7.7 Errors: `thiserror`

Covered in Part 3. Version 2 (2024) is a drop-in successor of 1.x with better `no_std` support.

### 7.8 Observability: `tracing`, `tracing-subscriber`, `tracing-appender`

`tracing` records **events** (log lines with typed fields) inside **spans** (units of work with a start and end). Fields are structured, not interpolated, so JSON logs are queryable.

```rust
let span = tracing::info_span!("request", correlation = %id, %method, %path);
next.run(request).instrument(span).await;           // every event inside inherits the fields
tracing::info!(provider = "openai-compatible", ms, "LLM answered");
```

`%x` records with `Display`, `?x` with `Debug`. `tracing-subscriber` decides what is kept and where it goes; rica composes layers: an `EnvFilter` (default `info,sqlx=warn`, override with `RUST_LOG`), a console layer, and a JSON layer writing to a daily rolling file from `tracing-appender`. The `WorkerGuard` returned by the non-blocking writer must stay alive until exit, or the last lines are lost; rica wraps it in `LogGuard` (`foundation/src/log.rs`). To export traces to Jaeger, Tempo or Honeycomb, add `tracing-opentelemetry` and `opentelemetry-otlp`.

### 7.9 Utilities: `uuid`, `chrono`, `dirs`, `tempfile`

- **uuid**: `Uuid::new_v4()` makes the correlation id. Consider `v7` (time-ordered) for database keys.
- **chrono**: `Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)` gives sortable UTC text (`time.rs`). rica drops default features to avoid the time-zone database. The newer `jiff` crate is a strong alternative with correct time-zone arithmetic; `time` is the other established option.
- **dirs**: `dirs::data_dir()` returns the platform’s per-user data folder.
- **tempfile**: `tempfile::tempdir()` returns a folder deleted when the value drops: RAII applied to tests.

### 7.10 Security: `argon2`, `rand_core`, `sha2`, `hex`, `base64ct`, `rpassword`

These come from the RustCrypto project, pure Rust and audited. rica’s auth design uses them in two ways:

```rust
// password.rs: slow, salted hash for passwords
let salt = SaltString::generate(&mut OsRng);
Argon2::default().hash_password(password.as_bytes(), &salt)?.to_string();

// token.rs: opaque random token, only its fingerprint is stored
let mut bytes = [0u8; 32];
OsRng.fill_bytes(&mut bytes);
let token = Base64UrlUnpadded::encode_string(&bytes);
let stored = hex::encode(Sha256::digest(token.as_bytes()));
```

Two design points worth copying: a decoy hash makes an unknown login take as long as a wrong password, so timing does not reveal which accounts exist; and storing only SHA-256 fingerprints means a stolen database holds no usable tokens. `base64ct` is constant-time, so encoding secrets leaks nothing through timing. `rpassword::prompt_password` reads the first admin’s password at the terminal (`commands.rs`).

Note: `rand_core` 0.6 and `argon2` 0.5 belong to the RustCrypto generation before `rand` 0.9; upgrading one means upgrading them together.

## Part 8 — Advanced Rust

The advanced part of Rust is mostly about encoding rules in types, generating code, and stepping outside the borrow checker safely. rica touches some of it; the rest you will meet in libraries.

### 8.1 Type-level design patterns

| Pattern | What it buys | Example |
| --- | --- | --- |
| Newtype | A distinct type over an existing one; add traits, forbid mix-ups | `struct PathParam<T>(pub T)`, `struct LogGuard(...)` in rica; `struct UserId(i64)` |
| Typestate | Invalid state transitions do not compile | `Request<Unsent>` has `send()`, `Request<Sent>` does not |
| `PhantomData<T>` | Carry a type parameter with no data | units, typestate markers |
| Builder | Many optional settings, readable calls | `SqliteConnectOptions::new().filename(..).foreign_keys(true)` |
| Extension traits | Add methods to foreign types | `tower::ServiceExt` gives routers `.oneshot()` |
| Associated types | One output type per implementation | `type Rejection = Error;` in rica’s extractors |
| Const generics | Values as type parameters | `[u8; 32]`, `struct Matrix<const R: usize, const C: usize>` |
| GATs | Associated types with their own generics | lending iterators |
| Sealed traits | Public trait nobody outside can implement | API stability |

### 8.2 Macros

**Declarative macros** (`macro_rules!`) match token patterns and expand to code. Use them to remove repetitive boilerplate.

```rust
macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}
let codes = hashmap! { "invalid" => 400, "not_found" => 404 };
```

**Procedural macros** are Rust functions that run in the compiler and transform token streams. Three kinds: derive (`#[derive(Serialize)]`), attribute (`#[tokio::main]`, `#[tokio::test]`), and function-like (`sqlx::query!`). Not every macro ending in `!` is procedural: `serde_json::json!` is declarative. They live in their own crate with `proc-macro = true` and are written with `syn` (parse), `quote` (generate) and `proc-macro2`. Run `cargo expand` (from `cargo-expand`) to see what any macro produced; try it on rica’s `#[tokio::main]`.

### 8.3 Unsafe Rust

`unsafe` unlocks five abilities: dereference raw pointers, call `unsafe` functions, implement `unsafe` traits (`Send`, `Sync` by hand), access mutable statics, and access union fields. It does not turn off the borrow checker. The discipline: keep `unsafe` blocks tiny, wrap them in a safe API, and write a `// SAFETY:` comment proving the invariant. In edition 2024, calls to unsafe functions inside an `unsafe fn` need their own `unsafe {}` block, and `extern` blocks must be written `unsafe extern`. rica has no `unsafe` code, which is normal for application code.

Check unsafe code with **Miri** (`cargo +nightly miri test`), an interpreter that detects undefined behaviour.

### 8.4 FFI and interoperability

| Target | Crate or tool | Direction |
| --- | --- | --- |
| C | `bindgen` (C headers to Rust), `cbindgen` (Rust to C headers) | both |
| C++ | `cxx`, `autocxx` | both, safe bridge |
| Python | `PyO3` + `maturin` | Rust extensions for Python, or embed Python |
| Node.js | `napi-rs` | Native Node modules |
| Java/Kotlin | `jni`, `uniffi` | Android, JVM |
| Swift/Kotlin | `uniffi` (Mozilla) | Mobile bindings from one definition |
| Browser | `wasm-bindgen`, `wasm-pack`, `trunk` | Rust in WebAssembly |
| .NET | `csbindgen` | C# P/Invoke from Rust |

### 8.5 Performance

```toml
[profile.release]
lto = "fat"            # whole-program optimisation
codegen-units = 1      # slower build, faster code
panic = "abort"        # smaller binary, no unwinding
strip = true
```

Measure before optimising. **Benchmarks**: `criterion` (statistical) or `divan` (simpler, newer). **Profiling**: `cargo flamegraph`, `samply` (Firefox profiler UI), `perf`. **Binary size and compile time**: `cargo bloat`, `cargo llvm-lines`, `cargo build --timings`. **Allocators**: `mimalloc` or `jemalloc` (via `tikv-jemallocator`) often help heavily threaded servers. Common wins: avoid needless `clone()`, pre-size `Vec::with_capacity`, borrow `&str` instead of allocating `String`, use `Cow` when a value is usually unchanged. Faster linking: `mold` on Linux (the default linker for x86\_64 Linux became `rust-lld` in 2025).

### 8.6 Testing beyond `#[test]`

| Tool | Purpose |
| --- | --- |
| `cargo-nextest` | Faster, parallel test runner with clean output |
| `proptest`, `quickcheck` | Property-based testing: generate inputs, shrink failures |
| `insta` | Snapshot tests; review changes with `cargo insta review` |
| `mockall` | Mock objects from traits |
| `rstest` | Fixtures and parameterised tests |
| `cargo-fuzz`, `afl` | Fuzzing with libFuzzer or AFL |
| `cargo-llvm-cov`, `tarpaulin` | Code coverage |
| `wiremock` | Fake HTTP servers for client tests (useful for rica’s `reqwest` LLM client) |
| Miri | Undefined-behaviour detection |

### 8.7 Supply chain and quality gates

`cargo-deny` checks licences, bans and RustSec advisories; `cargo-audit` checks advisories only; `cargo-machete` and `cargo-udeps` find unused dependencies; `cargo-semver-checks` catches accidental breaking changes in a library. A reasonable CI line for rica: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo deny check`.

## Part 9 — The Rust ecosystem in 2026: useful crates by domain

Rust in 2026 covers web services, CLIs, desktop and mobile apps, data engineering, ML inference, embedded firmware and the Linux kernel. The tables below list the established choice first in each row. Check activity and downloads on [lib.rs](https://lib.rs) or [crates.io](https://crates.io) before adopting; this list is written from general knowledge, not a fresh survey.

### 9.1 Language features that landed recently

| Release | Feature | Why you care |
| --- | --- | --- |
| 1.75 (Dec 2023) | `async fn` and `impl Trait` in traits | Async traits without `async-trait`, when `dyn` is not needed |
| 1.80 (Jul 2024) | `LazyLock`, `LazyCell` in std | Replaces `lazy_static` and `once_cell` |
| 1.85 (Feb 2025) | Edition 2024; async closures (`async \|\| {}`) | rica’s edition; closures that return borrowing futures |
| 1.86 (Apr 2025) | Trait upcasting (`&dyn Sub` to `&dyn Super`) | Cleaner trait-object hierarchies |
| 1.88 (Jun 2025) | `let` chains in `if` and `while` (edition 2024) | `if let Some(x) = a && x > 3 { ... }` |
| 1.90 (Sep 2025) | `rust-lld` default linker on x86\_64 Linux | Noticeably faster links |

### 9.2 Servers, networking, data stores

| Need | Crates |
| --- | --- |
| Web framework | `axum` (rica), `actix-web`, `poem`, `salvo`, `rocket`; `loco` for a Rails-like full stack |
| gRPC, GraphQL | `tonic` + `prost`; `async-graphql` |
| HTTP client | `reqwest` (rica), `hyper` (low level), `ureq` (blocking, tiny) |
| WebSockets | `axum`’s built-in `ws`, `tokio-tungstenite` |
| SQL | `sqlx` (rica), `diesel`, `sea-orm`, `rusqlite`, `tokio-postgres`, `deadpool`/`bb8` pools |
| Embedded key-value stores | `redb`, `fjall`, `heed` (LMDB) |
| Cache, queues | `redis`, `moka` (in-process cache), `lapin` (AMQP), `rdkafka`, `async-nats` |
| Cloud | `aws-sdk-*` (official), `azure_*`, `google-cloud-*`, `object_store` (S3/GCS/Azure, one API) |
| TLS, crypto | `rustls` (with `aws-lc-rs` or `ring`), RustCrypto crates (rica), `jsonwebtoken` |
| Auth | `oauth2`, `openidconnect`, `axum-login`, `tower-sessions` |
| Config | `figment`, `config`, plain `serde` + `toml` (rica) |
| Validation | `validator`, `garde` |
| API docs | `utoipa` (OpenAPI from code), `aide` |
| Metrics, traces | `tracing` (rica), `metrics` + `metrics-exporter-prometheus`, `opentelemetry` |

### 9.3 Command-line and terminal

| Need | Crates |
| --- | --- |
| Argument parsing | `clap` (derive API), `argh`, `bpaf`, `pico-args` |
| Terminal UI | `ratatui` + `crossterm` |
| Prompts, progress | `dialoguer`, `inquire`, `indicatif`, `console`, `rpassword` (rica) |
| Files, paths | `walkdir`, `ignore` (gitignore-aware, from ripgrep), `globset`, `camino` (UTF-8 paths), `notify` (file watching) |
| Text processing | `regex`, `aho-corasick`, `memchr`, `unicode-segmentation` |
| Parsing | `nom`, `winnow`, `pest`, `chumsky`, `logos` (lexers) |
| Git | `gix` (pure Rust), `git2` (libgit2 bindings); rica shells out to `git` instead |

rica’s `rename-code` and `import-v0` subcommands are hand-parsed in `main.rs`. `clap` would give you `--help`, validation and shell completions with a derive; it is a good first refactor exercise.

### 9.4 Desktop, mobile, web front-end, games

| Need | Crates |
| --- | --- |
| Desktop app with web UI | `tauri` 2 (also iOS and Android); a natural fit for rica’s React front-end plus Rust back-end |
| Native GUI | `egui` (immediate mode), `iced` (Elm-like), `slint` (declarative, embedded too), `gpui` (from the Zed editor) |
| Full-stack Rust web UI | `leptos`, `dioxus` (web, desktop, mobile), `yew` |
| Games | `bevy` (ECS engine), `macroquad`, `wgpu` (GPU API) |

### 9.5 Data, AI and LLMs

| Need | Crates |
| --- | --- |
| DataFrames, analytics | `polars`, `arrow`, `datafusion` (SQL engine), `duckdb` bindings |
| Numerics | `ndarray`, `nalgebra`, `faer` |
| ML inference and training | `candle` (Hugging Face), `burn`, `ort` (ONNX Runtime), `tch` (libtorch) |
| Tokenizers, embeddings | `tokenizers`, `fastembed` |
| LLM clients and agents | `async-openai`, `rig`, `genai`; or plain `reqwest` + `serde_json` as rica does |
| Model Context Protocol | `rmcp`, the official Rust MCP SDK |
| Vector search | `qdrant-client`, `lancedb`, `hnsw_rs` |

### 9.6 Systems, embedded, WebAssembly

| Need | Crates |
| --- | --- |
| Embedded async | `embassy` (async executor and HALs), `rtic` |
| Microcontroller HALs | `esp-hal` (Espressif, vendor-supported), `stm32-hal`, `rp2040-hal`/`rp235x-hal`, `embedded-hal` traits |
| Flashing and debugging | `probe-rs` |
| WASM runtimes | `wasmtime`, `wasmer`; WASI components via `wit-bindgen` |
| OS and kernel | Rust for Linux (in-tree drivers), `x86_64`, `bootloader` |
| Lock-free, low-level | `crossbeam`, `parking_lot`, `bytes`, `zerocopy`, `bytemuck` |

### 9.7 Serialization and storage formats

`serde` sits under almost everything. Formats: `serde_json` (rica), `toml` (rica), `serde_yaml_ng` or `serde_yml` (the original `serde_yaml` is unmaintained), `quick-xml`, `csv`, `rmp-serde` (MessagePack), `ciborium` (CBOR), `postcard` (embedded), `bincode`, `prost` (Protocol Buffers). For zero-copy reads: `rkyv`. For Parquet: `parquet` from the Arrow project.

### 9.8 Rust as tooling for other languages

Many tools you may already use are written in Rust: `uv` and `ruff` (Python), Biome, Oxc and Rolldown (JavaScript), `ripgrep`, `fd`, `bat`, `zed`, and Deno. Reading their source is a good way to see large, idiomatic Rust codebases.

## Part 10 — Learning path and exercises

The path has five stages, about two to three weeks part-time for someone with your background. Each stage ends with a change you could actually make in rica. Do the exercises in `rusttrn`, on a copy of the code or on a branch of rica.

### Stage 1 — Ownership in your fingers (Parts 1, 2, 5)

- [ ] Do [Rustlings](https://github.com/rust-lang/rustlings) up to `smart_pointers`.
- [ ] Rewrite `tasks::spawn`’s pruning loop (`tasks.rs`) as a single iterator chain, and explain why `all.values()` must finish before `all.remove()` runs.
- [ ] Write a `struct Version { major: u32, minor: u32, patch: u32 }` with `FromStr`, `Display`, `PartialOrd` and unit tests. Compare with `foundation::branches::version`.

### Stage 2 — Errors and types (Parts 3, 4)

- [ ] Add an `Error::Unavailable` variant (HTTP 503) to `foundation/src/error.rs`. Let the compiler list every `match` you must update.
- [ ] Write a newtype `TraceId(String)` that can only be built through a validating constructor, and use it in one function of `rica/src/specs/trace_id.rs`.
- [ ] Run `cargo tree -i tokio`, `cargo tree -d` (duplicate versions) and `cargo clippy -- -W clippy::pedantic` on rica, and read what they report.

### Stage 3 — Async and the web stack (Parts 6, 7.2 to 7.5)

- [ ] Build a small axum service in `rusttrn`: one route, `AppState` with an `Arc`, an sqlx SQLite pool, a custom extractor, and a test using `tower::ServiceExt::oneshot`.
- [ ] Add a `tower-http` `TimeoutLayer` to rica’s router and write the test that proves a slow handler gets a 408.
- [ ] Make `OpenAiCompatible` reuse one `reqwest::Client` instead of building one per call, then test it against a fake server with `wiremock`.
- [ ] Replace the `static TASKS: Mutex<Option<HashMap<..>>>` with a `LazyLock<Mutex<HashMap<..>>>` and explain what `Option` was working around.

### Stage 4 — Observability and security (Parts 7.8, 7.10)

- [ ] Add `tracing::instrument` to two sqlx-heavy functions and read the JSON log in the data folder.
- [ ] Write a property test with `proptest` showing `token::fingerprint` is stable and that `new_token` never repeats in 10,000 draws.
- [ ] Plan the `rand_core` 0.6 to 0.9 and `argon2` 0.5 upgrade: list what breaks with `cargo update --dry-run` and the changelogs.

### Stage 5 — Advanced (Parts 8, 9)

- [ ] Write a `macro_rules!` that generates the `code()` and `status()` match arms of `Error` from one table.
- [ ] Replace rica’s hand-parsed CLI in `main.rs` with `clap` derive, keeping the same commands.
- [ ] Benchmark `red_thread` search with `divan`, profile it with `samply`, and try one optimisation.
- [ ] Write a tiny derive macro (`#[derive(Describe)]`) with `syn` and `quote` that prints a struct’s field names.

### Reading list

| Resource | For |
| --- | --- |
| [The Rust Programming Language](https://doc.rust-lang.org/book/) | The official book; skim chapters you know, read 4, 10, 15, 16 closely |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | Short runnable snippets |
| [Async Book](https://rust-lang.github.io/async-book/) and the [Tokio tutorial](https://tokio.rs/tokio/tutorial) | Part 6 in depth |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) | How good libraries are shaped |
| [The Rustonomicon](https://doc.rust-lang.org/nomicon/) | Unsafe Rust |
| [The Little Book of Rust Macros](https://veykril.github.io/tlborm/) | Part 8.2 |
| *Rust for Rustaceans* (Jon Gjengset) | The best book for experienced programmers moving to advanced Rust |
| *Zero To Production In Rust* (Luca Palmieri) | A full axum/sqlx service, very close to rica’s stack |
| [This Week in Rust](https://this-week-in-rust.org/) | Staying current |
