//! Exercise 1.2: rewrite rica's task-pruning loop as an iterator chain.
//!
//! In rica, `foundation/src/tasks.rs` keeps at most `KEPT` background tasks in a `HashMap<u64, Task>`. When the map
//! is full, `spawn` forgets the oldest FINISHED tasks (smallest ids) to make room for one more; a running task is
//! never forgotten. `prune_loop` below is that code, unchanged except for its signature.
//!
//! Your job:
//!
//! 1. Write `prune_chain` with the same behaviour, using iterator adapters instead of a mutable `Vec` and a `for`
//!    loop. The tests compare it with `prune_loop` on several maps.
//! 2. Answer in `stage1/README.md`: why must `all.values()` be fully consumed (collected) before `all.remove()` can
//!    run? What would the compiler say if you tried to remove inside the same chain, and which rule of Part 1.4 is
//!    it enforcing?
//!
//! Run: `cargo test -p stage1 prune`

use std::collections::HashMap;

/// A background task, reduced to what pruning needs. In rica it also has a kind, a start time and a result.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: u64,
    pub state: &'static str,
}

impl Task {
    pub fn running(id: u64) -> Task {
        Task { id, state: "running" }
    }

    pub fn done(id: u64) -> Task {
        Task { id, state: "done" }
    }
}

/// rica's loop (reference: do not change it). Leaves room for one more task when the map holds `kept` or more.
pub fn prune_loop(all: &mut HashMap<u64, Task>, kept: usize) {
    if all.len() >= kept {
        let mut finished: Vec<u64> = all.values().filter(|t| t.state != "running").map(|t| t.id).collect();
        finished.sort();
        for old in finished.iter().take(all.len() + 1 - kept) {
            all.remove(old);
        }
    }
}

/// Your version: same result as `prune_loop`, written as iterator chains.
///
/// Hints: `filter`, `map`, `collect`, then `sorted` ids; `Vec::sort` returns `()`, so it cannot sit in a chain
/// (look at `sort_unstable` too, and ask whether ids can be equal). `take` and `for_each` finish the job. A
/// different route: `HashMap::retain` with a cut-off id. Which one reads better?
pub fn prune_chain(all: &mut HashMap<u64, Task>, kept: usize) {
    let _ = (all, kept);
    todo!("exercise 1.2: rewrite prune_loop as an iterator chain")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(tasks: &[Task]) -> HashMap<u64, Task> {
        tasks.iter().map(|t| (t.id, t.clone())).collect()
    }

    /// Runs both versions on copies of the same map and compares what is left.
    fn same(tasks: &[Task], kept: usize) -> HashMap<u64, Task> {
        let mut expected = map(tasks);
        prune_loop(&mut expected, kept);
        let mut actual = map(tasks);
        prune_chain(&mut actual, kept);
        assert_eq!(actual, expected, "kept = {kept}, tasks = {tasks:?}");
        actual
    }

    #[test]
    fn prune_loop_is_the_reference() {
        let mut all = map(&[Task::done(1), Task::running(2), Task::done(3)]);
        prune_loop(&mut all, 3);
        assert!(!all.contains_key(&1), "the oldest finished task goes first");
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn prune_chain_keeps_everything_below_the_limit() {
        let left = same(&[Task::done(1), Task::done(2)], 3);
        assert_eq!(left.len(), 2);
    }

    #[test]
    fn prune_chain_removes_the_oldest_finished_task_at_the_limit() {
        same(&[Task::done(5), Task::done(2), Task::done(9)], 3);
    }

    #[test]
    fn prune_chain_never_removes_a_running_task() {
        let left = same(&[Task::running(1), Task::done(2), Task::running(3)], 3);
        assert!(left.contains_key(&1) && left.contains_key(&3));
    }

    #[test]
    fn prune_chain_does_nothing_when_every_task_is_running() {
        let left = same(&[Task::running(1), Task::running(2)], 2);
        assert_eq!(left.len(), 2);
    }

    #[test]
    fn prune_chain_removes_several_when_far_over_the_limit() {
        let tasks: Vec<Task> = (1..=10).map(|id| if id % 3 == 0 { Task::running(id) } else { Task::done(id) }).collect();
        let left = same(&tasks, 4);
        assert!(left.values().filter(|t| t.state == "running").count() == 3);
    }
}
