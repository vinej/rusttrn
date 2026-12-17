# Stage 1 — Ownership in your fingers

Tutorial Parts 1, 2 and 5. Done when every box is ticked and `cargo test -p stage1 -- --include-ignored` is green.

- [ ] **1.1** Rustlings up to `19_smart_pointers` (`cd ../rustlings && rustlings`).
- [ ] **1.2** `src/prune.rs`: rica's task-pruning loop as an iterator chain, and the answer below.
- [ ] **1.3** `src/version.rs`: `Version` with `FromStr`, `Display`, `PartialOrd`; stretch: `bumped`.

## 1.1 Rustlings

Exercises `00_intro` to `19_smart_pointers` (76 files, plus the quizzes along the way). Each folder has a `README.md` that points to the chapter of
the Rust book. Compare with `rustlings/solutions/` only after an exercise passes. Rustlings keeps your progress in
`rustlings/.rustlings-state.txt`; commit it with your solutions.

## 1.2 rica's prune loop

Source: `rica/service/foundation/src/tasks.rs`, in `spawn`. Write `prune_chain`; the tests compare it with the
original `prune_loop`.

```sh
cargo test -p stage1 prune
```

**Question.** Why must `all.values()` be fully consumed (collected) before `all.remove()` can run? What does the
compiler say if you remove inside the same chain, and which rule of Part 1.4 is it enforcing? Try it, and paste the
error code (`E0…`) here.

> Your answer:

**Question.** `prune_chain` with `collect` + `for_each`, or with `HashMap::retain` and a cut-off id: which reads
better, and which does less work?

> Your answer:

## 1.3 A `Version` type

rica keeps versions as strings and splits them inside `next_version`
(`rica/service/foundation/src/branches/version.rs`). Build the type it could use instead.

```sh
cargo test -p stage1 version                       # steps 1 to 3
cargo test -p stage1 version -- --include-ignored  # with the stretch
```

**Question.** Would `#[derive(PartialOrd, Ord)]` give the same order as your hand-written `partial_cmp`? What would
break if the fields were declared `patch, minor, major`?

> Your answer:

**Question.** What would rica's `next_version` gain from this type? Name one bug that becomes impossible.

> Your answer:
