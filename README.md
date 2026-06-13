# Rust Bitcoin Curriculum

An 8-week cohort curriculum for learning Rust by building a toy Bitcoin ecosystem from scratch.

Based on [*Building Bitcoin in Rust*](https://braiins.com/books/building-bitcoin-in-rust) by Lukáš Hozda (Braiins, 2024). Learners with no prior Rust or Bitcoin experience work through the book week by week, ending with a working library, CPU miner, node, and CLI wallet.

## Curriculum

Full syllabus, week-by-week plan, assessment weights, and TA notes:

**→ [CURRICULUM.md](CURRICULUM.md)**

## Repository layout

| Path | Purpose |
|---|---|
| [CURRICULUM.md](CURRICULUM.md) | 8-week syllabus, book mapping, rubrics |
| [exercises/](exercises/) | Weekly assignments, in-class exercises, and automated tests |
| [exercises/cohort-workspace/](exercises/cohort-workspace/) | Shared Bitcoin project (`lib`, `miner`, `node`, `wallet`) — Weeks 2–8 |
| [exercises/run-week.sh](exercises/run-week.sh) | Run automated checks for a given week (0–8) |
| [exercises/GRADING.md](exercises/GRADING.md) | How CI and TA grading fit together |

Each week folder (`exercises/week-N/`) contains instructions, checklists, and tests. Implementation work for the Bitcoin project lives in `exercises/cohort-workspace/` — not duplicated per week.

## Quick start

**Optional Week 0 — verify your environment:**

```bash
cd exercises/cohort-workspace && cargo check
cd exercises/week-0/assignment/starter/setup-check && cargo test
```

**Run checks for a week:**

```bash
chmod +x exercises/run-week.sh
./exercises/run-week.sh 4
```

Start with [exercises/week-0/README.md](exercises/week-0/README.md) or jump to the week matching your cohort schedule. Each week's README explains what to read, where to edit code, and how to verify your work.

## What learners build

By the end of the cohort, learners implement:

1. **`lib`** — types, hashing, crypto, blockchain logic, UTXOs, CBOR persistence
2. **`miner`** — offline and networked CPU miner (Tokio)
3. **`node`** — peer sync, block templates, mempool handling
4. **`wallet`** — CLI wallet with key management and transaction signing

The Week 8 capstone demos the full lifecycle: create a transaction → mempool → mine → confirm → spend.

## References

- [Building Bitcoin in Rust (book)](https://braiins.com/books/building-bitcoin-in-rust)
- [Book source repository](https://github.com/braiins/build-bitcoin-in-rust)
- [Rustlings](https://github.com/rust-lang/rustlings) — recommended for Rust beginners (Week 0)
