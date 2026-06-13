# Week 6 — CPU Miner

**Book:** pp. 274–308  
**Milestone:** Offline miner + networked miner (mock node)

---

## Start here

This week you implement **message framing in `lib`** and the **`miner` crate**. You are **not** writing code inside `week-6/` itself.

| What | Where |
|---|---|
| **Network messages** | [`exercises/cohort-workspace/lib/src/network.rs`](../../cohort-workspace/lib/src/network.rs) |
| **Miner library + CLI** | [`exercises/cohort-workspace/miner/`](../../cohort-workspace/miner/) |
| **This week's instructions** | You are reading them — this file |
| **Automated checks** | [`assignment/tests/`](assignment/tests/) |
| **Mock node spec** | [`assignment/mock-node-spec.md`](assignment/mock-node-spec.md) |
| **Futures write-up** | [`assignment/futures-writeup-template.md`](assignment/futures-writeup-template.md) |

**Prerequisite:** Week 5 complete — `mine_block`, `add_block`, and CBOR persistence must work.

The `week-6/assignment/starter/` folder has **no code to write** — only a pointer to the workspace.

---

## What to do (step by step)

1. **Read** the book chapter (pp. 274–308): offline miner, lazy futures, Tokio, length-prefixed CBOR messages.
2. **Open** [`cohort-workspace/lib/src/network.rs`](../../cohort-workspace/lib/src/network.rs) and [`cohort-workspace/miner/`](../../cohort-workspace/miner/).
3. **Search for `TODO Week 6`** in those files.
4. **Implement** offline mining first, then message encode/decode, then networked miner CLI.
5. **Verify**:

   ```bash
   cd exercises/week-6/assignment/tests && cargo test
   ```

6. **Test against the mock node** per [`assignment/mock-node-spec.md`](assignment/mock-node-spec.md).
7. **Submit** the futures write-up using [`assignment/futures-writeup-template.md`](assignment/futures-writeup-template.md).

Quick sanity check:

```bash
cd exercises/cohort-workspace && cargo build --bin miner
```

---

## Where each piece goes

| Location | What you implement (Week 6) | Book ref |
|---|---|---|
| [`lib/src/network.rs`](../../cohort-workspace/lib/src/network.rs) | `Message` enum; `encode` / `decode` with 4-byte big-endian length prefix + CBOR body | pp. 277+ |
| [`miner/src/lib.rs`](../../cohort-workspace/miner/src/lib.rs) | `mine_block` — brute-force nonce until header hash matches target | pp. 274+ |
| [`miner/src/main.rs`](../../cohort-workspace/miner/src/main.rs) | Offline CLI (template file, step size, difficulty override) + networked mode (connect, receive template, submit block) | pp. 274–308 |

### Leave for Week 7 (do not implement yet)

- [`../node/`](../../cohort-workspace/node/) — full node (`TODO Week 7`)
- Real peer sync and block handler — your miner talks to a **mock node** this week

Also skip [`../wallet/`](../../cohort-workspace/wallet/) until Week 8.

---

## What the tests check

Running `cargo test` in [`assignment/tests/`](assignment/tests/) checks:

- `Message::Ping` and `Message::BlockTemplate` encode/decode round-trip
- Truncated buffers are rejected on decode
- `miner::mine_block` finds a valid nonce for an easy target (`U256::MAX`)

See [`assignment/tests/tests/week6_miner.rs`](assignment/tests/tests/week6_miner.rs) for the exact assertions.

Manual acceptance against the TA mock node is described in [`assignment/mock-node-spec.md`](assignment/mock-node-spec.md).

---

## In-class exercises

### IC6.1 — Offline mine (25 min)

CLI reads block template file, mines at easy difficulty, prints header hash.

### IC6.2 — Message framing (20 min)

Implement length-prefixed CBOR encode/decode for your `Message` enum (see [in-class/message-framing.md](in-class/message-framing.md)).

### IC6.3 — Mock node handshake (25 min)

Connect to TA mock node: receive template → return mined block.

---

## Weekly assignment checklist

- [ ] `Message::encode` / `decode` in `lib/src/network.rs`
- [ ] **Offline miner** — CLI: template path, step size, optional difficulty override
- [ ] **Networked miner** — Tokio; connect to mock node; submit mined block
- [ ] `cargo test` in `week-6/assignment/tests` passes
- [ ] Mock node acceptance checklist complete (see mock-node spec)
- [ ] **Write-up** (≤1 page): Rust lazy futures vs JS promises (pp. 282–283) with a code snippet from your miner

Mock node spec: [`assignment/mock-node-spec.md`](assignment/mock-node-spec.md)  
Write-up template: [`assignment/futures-writeup-template.md`](assignment/futures-writeup-template.md)  
Concept review: [`knowledge-check.md`](knowledge-check.md)

---

## Rubric (100 pts)

| Criterion | Points |
|---|---|
| Offline miner | 30 |
| Message protocol | 25 |
| Networked miner | 30 |
| Write-up | 15 |
