# Week 5 — Library Part II

**Book:** pp. 216–273  
**Milestone:** Complete the `lib` crate — mining, validation, UTXOs, persistence

---

## Start here

This week you **finish the shared Bitcoin library**. You are **not** writing code inside `week-5/` itself.

| What | Where |
|---|---|
| **Your code** (edit this) | [`exercises/cohort-workspace/lib/`](../../cohort-workspace/lib/) |
| **This week's instructions** | You are reading them — this file |
| **Automated checks** | [`assignment/tests/`](assignment/tests/) |
| **Integration demo (TA gate)** | [`assignment/integration-demo.md`](assignment/integration-demo.md) |

**Prerequisite:** Week 4 must be done first (`Hash`, crypto, core types). Search for remaining `TODO Week 4` stubs and finish them before starting Week 5.

The `week-5/assignment/starter/` folder has **no code to write** — only a pointer to the workspace.

---

## What to do (step by step)

1. **Read** the book chapter (pp. 216–273): difficulty, `add_block`, UTXOs, CBOR persistence, utility binaries.
2. **Open** [`exercises/cohort-workspace/lib/`](../../cohort-workspace/lib/) in your editor.
3. **Search for `TODO Week 5`** — every stub for this week is marked that way.
4. **Implement** the items in the table below (follow the book; keep Week 4 code working).
5. **Verify** from this folder's test crate:

   ```bash
   cd exercises/week-5/assignment/tests && cargo test
   ```

6. **Run the integration demo** and prepare submission per [`assignment/integration-demo.md`](assignment/integration-demo.md).  
   **Gate:** TA must sign off before Week 6.

Quick sanity check:

```bash
cd exercises/cohort-workspace && cargo check
```

---

## Where each piece goes

All paths below are under **`exercises/cohort-workspace/lib/`** unless noted.

| File | What you implement (Week 5) | Book ref |
|---|---|---|
| [`src/types/blockchain.rs`](../../cohort-workspace/lib/src/types/blockchain.rs) | `add_block`, `mine_block`; UTXO updates; validation (prev hash, difficulty, duplicate spends) | pp. 216–250 |
| [`src/util.rs`](../../cohort-workspace/lib/src/util.rs) | `Saveable` trait usage; `MerkleRoot` if the book requires it | pp. 256–260 |
| [`src/types/block.rs`](../../cohort-workspace/lib/src/types/block.rs) | Header hashing, difficulty helpers as needed | pp. 216–224 |
| [`src/types/transaction.rs`](../../cohort-workspace/lib/src/types/transaction.rs) | Validation helpers, coinbase vs spend logic | pp. 225+ |
| [`src/types.rs`](../../cohort-workspace/lib/src/types.rs) | Submodule layout refactor if the book splits types | pp. 251–255 |
| [`src/error.rs`](../../cohort-workspace/lib/src/error.rs) | Add variants for validation failures you encounter | pp. 225+ |
| **Utility binaries** (add to `lib/` or workspace) | `block_gen`, `tx_gen`, `block_print`, `tx_print` — names may match your book port | pp. 260+ |

### Leave for Week 6 (do not implement yet)

- [`src/network.rs`](../../cohort-workspace/lib/src/network.rs) — `Message::encode` / `decode` (`TODO Week 6`)
- [`../miner/`](../../cohort-workspace/miner/) — offline and networked miner
- [`../node/`](../../cohort-workspace/node/) — until Week 7
- [`../wallet/`](../../cohort-workspace/wallet/) — until Week 8

---

## What the tests check

Running `cargo test` in [`assignment/tests/`](assignment/tests/) loads **your** `cohort-workspace/lib` and checks:

- `mine_block` finds a nonce that satisfies the chain target
- `add_block` extends the chain by one block
- Blocks with wrong `prev_block_hash` are rejected
- CBOR save → load round-trip preserves block count (`Saveable` on `Blockchain`)

See [`assignment/tests/tests/week5_lib.rs`](assignment/tests/tests/week5_lib.rs) for the exact assertions.

---

## In-class exercises

### IC5.1 — UTXO trace (20 min)

On paper: 3 transactions (1 coinbase + 2 spends). Compute UTXO set. Compare with `block_print` output.

### IC5.2 — Mine locally (25 min)

Mine one block at easy difficulty; print nonce and block hash.

### IC5.3 — Reject invalid block (15 min)

Submit block with wrong `prev_block_hash`; assert correct error variant.

### IC5.4 — CBOR round-trip (15 min)

Save chain to file, reload, assert equality (pp. 256+).

---

## Weekly assignment checklist

- [ ] Difficulty adjustment + mining loop (pp. 216–224)
- [ ] `add_block`, validation, UTXO set, mempool cleanup (pp. 225–250)
- [ ] Split `types` into submodules if not done (pp. 251–255)
- [ ] `Saveable` trait + ciborium persistence on `Blockchain` (pp. 256–260)
- [ ] Utility binaries: `block_gen`, `tx_gen`, `block_print`, `tx_print`
- [ ] **Demo:** 5-block chain + UTXO printout (paste log for TA)
- [ ] `cargo test` in `week-5/assignment/tests` passes
- [ ] TA integration check passes — required before Week 6

Integration script and submit format: [`assignment/integration-demo.md`](assignment/integration-demo.md)  
Concept review: [`knowledge-check.md`](knowledge-check.md)

---

## Rubric (100 pts)

| Criterion | Points |
|---|---|
| Mining + difficulty | 25 |
| Validation | 25 |
| UTXO/mempool | 25 |
| Serialization | 15 |
| Utilities | 10 |
