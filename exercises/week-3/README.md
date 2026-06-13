# Week 3 — Taming Rust

**Book:** pp. 93–156  
**Milestone:** Rust fundamentals solid — **no `lib` code yet**

## In-Class Exercises

### IC3.1 — String surgery (10 min)
Given `let s: &str = "block";`, produce a owned `String`, append `"chain"`, take a slice of first 5 chars. When use `&str` vs `String`?

### IC3.2 — Enum state machine (15 min)
Complete `validate_height` pattern matching in [assignment/rust-kata/src/calc.rs](assignment/rust-kata/src/calc.rs) during class.

### IC3.3 — Iterator pipeline (15 min)
Implement `sum_for_prefix` in [assignment/rust-kata/src/iterators.rs](assignment/rust-kata/src/iterators.rs) using `iter` + `filter` + `map` + `sum`.

### IC3.4 — Debug battle (20 min)
Fix [in-class/borrow_checker_bugs.rs](in-class/borrow_checker_bugs.rs) — three snippets with borrow errors.

## Weekly Assignment

Complete all TODOs in [assignment/rust-kata/](assignment/rust-kata/):

```bash
cd assignment/rust-kata
cargo test
cargo clippy -- -D warnings
```

**Checkpoint:** ≥70% on knowledge check + all tests pass → unlock Week 4.

## Rubric (100 pts)
| Criterion | Points |
|---|---|
| Types/traits (calc.rs) | 30 |
| Errors (errors.rs) | 25 |
| Iterators (iterators.rs) | 25 |
| Clippy clean | 20 |

See [knowledge-check.md](knowledge-check.md).
