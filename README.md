# rusttrn — Rust training

Exercises for the tutorial **Rust from basics to advanced: a 2026 tutorial built around rica**, following its Part 10
"Learning path and exercises". The live doc is <https://claude.ai/artifact/VJ5uvj4pkwLsYeXdUBsJo5>; a snapshot is in
[`doc/TUTORIAL.md`](doc/TUTORIAL.md).

| Folder | What | Status |
| --- | --- | --- |
| `rustlings/` | [Rustlings](https://github.com/rust-lang/rustlings) 6.5, standalone project (excluded from the workspace) | Stage 1, exercise 1.1 |
| `stage1/` | Ownership in your fingers: rica's prune loop, a `Version` type | Stage 1, exercises 1.2 and 1.3 |

Stages 2 to 5 will be added as `stage2/` … `stage5/` packages in the same workspace.

## Setup

Rustlings is installed in `~/.cargo/bin`, which is not on the PATH yet. Add it once to your shell profile:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

## Working

```sh
cd rustlings && rustlings          # interactive: watches files, runs the current exercise
cargo test -p stage1               # from the repository root: all stage-1 tests
cargo test -p stage1 prune         # only exercise 1.2
cargo clippy --all-targets         # lint, as rica's CI would
```

An exercise is a `todo!()` to replace. Its tests fail until you solve it; that is the starting point, not a bug.
