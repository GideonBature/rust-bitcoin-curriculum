# Week 2 — Setup & First Contact

**Book:** pp. 46–89  
**Milestone:** 4-crate workspace; ownership understood

## In-Class Exercises

### IC2.1 — Hello, workspace (20 min)
Create a workspace with members: `lib`, `miner`, `node`, `wallet` (pp. 65–66). Run `cargo check` from the root.

### IC2.2 — Ownership chain (15 min)
In [in-class/ownership_chain.rs](in-class/ownership_chain.rs), fix the compiler errors using moves and borrows.

### IC2.3 — Copy vs Move (10 min)
Complete [in-class/copy_vs_move.rs](in-class/copy_vs_move.rs). Explain why `u64` behaves differently from `String`.

### IC2.4 — Cargo fluency (10 min)
Run and document output of: `cargo check`, `cargo build`, `cargo test`, `cargo clippy`.

## Weekly Assignment

1. **Workspace** — [`cohort-workspace/`](../../cohort-workspace/) (4 crates: `lib`, `miner`, `node`, `wallet`) — **your project for Weeks 2–8**
2. **Ownership demo** — Complete TODOs in [starter/ownership-demo/](assignment/starter/ownership-demo/)
3. **Cargo log** — Fill in [starter/submission/cargo-log.md](assignment/starter/submission/cargo-log.md) with output from `cargo check` at the workspace root

```bash
cd exercises/cohort-workspace && cargo check
cd exercises/week-2/assignment/starter/ownership-demo && cargo test
cd exercises/week-2/assignment/tests && cargo test
```

## Rubric (100 pts)
| Criterion | Points |
|---|---|
| Workspace structure | 35 |
| Ownership demo | 35 |
| Cargo documentation | 20 |
| CI clean (fmt/clippy) | 10 |

See [knowledge-check.md](knowledge-check.md).
