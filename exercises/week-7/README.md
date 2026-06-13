# Week 7 — Bitcoin Node

**Book:** pp. 309–337  
**Milestone:** Node syncs peers; accepts Week 6 miner

---

## Start here

This week you implement the **`node` crate**. You are **not** writing code inside `week-7/` itself.

| What | Where |
|---|---|
| **Your code** (edit this) | [`exercises/cohort-workspace/node/`](../../cohort-workspace/node/) |
| **Shared types / messages** | [`exercises/cohort-workspace/lib/`](../../cohort-workspace/lib/) (read-only unless handler needs small helpers) |
| **This week's instructions** | You are reading them — this file |
| **Automated checks** | [`assignment/tests/`](assignment/tests/) |
| **Submission checklist** | [`assignment/node-checklist.md`](assignment/node-checklist.md) |

**Prerequisite:** Week 6 complete — `Message` framing and `miner` must work.

The `week-7/assignment/starter/` folder has **no code to write** — only a pointer to the workspace.

---

## What to do (step by step)

1. **Read** the book chapter (pp. 309–337): shared state, peer discovery, sync, message dispatch.
2. **Open** [`exercises/cohort-workspace/node/`](../../cohort-workspace/node/) in your editor.
3. **Search for `TODO Week 7`** in `node/src/lib.rs` and `node/src/main.rs`.
4. **Implement** `handle_message` first, then CLI + Tokio networking (port, peers, blockchain file).
5. **Verify**:

   ```bash
   cd exercises/week-7/assignment/tests && cargo test
   cargo build --manifest-path exercises/cohort-workspace/Cargo.toml --bin node
   ```

6. **Integration test:** run your Week 6 miner against your node; mine one block live.
7. **Before submitting**, walk through [`assignment/node-checklist.md`](assignment/node-checklist.md) and record a demo video.

Optional: start reading wallet chapter (pp. 338–364) for Week 8 homework time.

---

## Where each piece goes

| File | What you implement (Week 7) | Book ref |
|---|---|---|
| [`node/src/lib.rs`](../../cohort-workspace/node/src/lib.rs) | `handle_message` — route `Ping`, block templates, submitted blocks; return optional response | pp. 322+ |
| [`node/src/main.rs`](../../cohort-workspace/node/src/main.rs) | CLI: `--port`, peer addresses, `--blockchain-file`; load/create chain; peer sync; serve miners | pp. 309–337 |

You will use types from [`lib/`](../../cohort-workspace/lib/):

- `btclib::network::Message` (implemented in Week 6)
- `btclib::types::Blockchain` (implemented in Week 5)

Shared state: use `DashMap` / `RwLock` as the book describes — **no `.await` while holding a write lock**.

### Leave for Week 8 (do not implement yet)

- [`../wallet/`](../../cohort-workspace/wallet/) — CLI wallet (`TODO Week 8`)

---

## What the tests check

Running `cargo test` in [`assignment/tests/`](assignment/tests/) checks:

- `handle_message(Message::Ping)` returns without panicking (document your ping/pong behavior)
- `handle_message(Message::SubmitBlock(...))` is recognized (ok or structured error — not panic)
- `node` crate compiles and links against `btclib`

See [`assignment/tests/tests/week7_node.rs`](assignment/tests/tests/week7_node.rs) for the exact assertions.

Full acceptance (two nodes syncing, miner integration, demo video) is in [`assignment/node-checklist.md`](assignment/node-checklist.md).

---

## In-class exercises

### IC7.1 — Shared state (15 min)

Initialize blockchain in `RwLock`/`DashMap`; concurrent reads; single writer pattern — no await while holding write lock.

### IC7.2 — Message dispatch (20 min)

Whiteboard `match msg { ... }` routing table for all protocol variants (pp. 322+). See [in-class/dispatch-table.md](in-class/dispatch-table.md).

### IC7.3 — End-to-end (30 min)

Run Week 6 miner against your node; mine one block live.

---

## Weekly assignment checklist

- [ ] CLI: `--port`, peer addresses, `--blockchain-file`
- [ ] Load or create chain on startup; rebuild UTXOs
- [ ] Connect to peer nodes; sync blocks
- [ ] Handler: block templates for miners, accept submitted blocks
- [ ] `cargo test` in `week-7/assignment/tests` passes
- [ ] `cargo build --bin node` succeeds
- [ ] **Demo video** (2–3 min): miner + node + `block_print` showing new height

Full checklist: [`assignment/node-checklist.md`](assignment/node-checklist.md)  
Concept review: [`knowledge-check.md`](knowledge-check.md)

Optional: **Network day** — connect with classmates' nodes; TA maps peer graph.

---

## Rubric (100 pts)

| Criterion | Points |
|---|---|
| Miner integration | 30 |
| Peer sync | 25 |
| Message dispatch | 25 |
| Stability (no deadlocks) | 10 |
| Demo video | 10 |
