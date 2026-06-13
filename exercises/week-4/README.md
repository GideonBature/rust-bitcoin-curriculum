# Week 4 — Library Part I

**Book:** pp. 157–215  
**Milestone:** Types, `Hash`, crypto, and errors in the `lib` crate

---

## Start here

This week you implement the **first half of the shared Bitcoin library**. You are **not** writing code inside `week-4/` itself.

| What | Where |
|---|---|
| **Your code** (edit this) | [`exercises/cohort-workspace/lib/`](../../cohort-workspace/lib/) |
| **This week's instructions** | You are reading them — this file |
| **Automated checks** | [`assignment/tests/`](assignment/tests/) |
| **Submission checklist** | [`assignment/checklist.md`](assignment/checklist.md) |

The `week-4/assignment/starter/` folder has **no code to write** — only a pointer to the workspace. Same idea as Week 1: instructions and tests live here; the actual work lives elsewhere.

---

## What to do (step by step)

1. **Read** the book chapter (pp. 157–215), especially module layout (pp. 159–163), crypto (pp. 175–176), and `Hash` (pp. 177–179).
2. **Open** [`exercises/cohort-workspace/lib/`](../../cohort-workspace/lib/) in your editor.
3. **Search for `TODO Week 4`** — every stub you must fill in this week is marked that way.
4. **Implement** the items in the table below (follow the book; match the types already scaffolded).
5. **Verify** from this folder's test crate:

   ```bash
   cd exercises/week-4/assignment/tests && cargo test
   ```

6. **Before submitting**, walk through [`assignment/checklist.md`](assignment/checklist.md).

Quick sanity check that the workspace still compiles:

```bash
cd exercises/cohort-workspace && cargo check
```

---

## Where each piece goes

All paths below are under **`exercises/cohort-workspace/lib/`**.

| File | What you implement (Week 4) | Book ref |
|---|---|---|
| [`src/sha256.rs`](../../cohort-workspace/lib/src/sha256.rs) | `Hash::hash` (CBOR + `sha256` crate), `Hash::matches_target` | pp. 177–179 |
| [`src/crypto.rs`](../../cohort-workspace/lib/src/crypto.rs) | `PrivateKey`, `PublicKey`, `Signature`; `generate`, `sign`, `verify` via `k256` + `ecdsa` | pp. 175–176 |
| [`src/error.rs`](../../cohort-workspace/lib/src/error.rs) | Review `BtcError` — extend if your crypto/types need more variants | pp. 202+ |
| [`src/types/block.rs`](../../cohort-workspace/lib/src/types/block.rs) | Types are scaffolded — make sure they compile and construct cleanly | pp. 159+ |
| [`src/types/transaction.rs`](../../cohort-workspace/lib/src/types/transaction.rs) | Same — inputs/outputs wired to your crypto types | pp. 159+ |
| [`src/types/blockchain.rs`](../../cohort-workspace/lib/src/types/blockchain.rs) | `Blockchain::new()` only — **do not** implement `add_block` yet | — |
| [`src/lib.rs`](../../cohort-workspace/lib/src/lib.rs) | `U256` and module exports — already wired; adjust only if the book requires | pp. 159–163 |
| [`Cargo.toml`](../../cohort-workspace/lib/Cargo.toml) | Dependencies are pre-listed — add any the book calls for if missing | pp. 159–163 |

### Leave for Week 5 (do not implement yet)

These files contain `TODO Week 5` markers — ignore them this week:

- `Blockchain::add_block`, `mine_block`, `Saveable` load/save in [`types/blockchain.rs`](../../cohort-workspace/lib/src/types/blockchain.rs)
- Mining, UTXO validation, utility binaries — see [Week 5 README](../week-5/README.md)

Also skip [`src/network.rs`](../../cohort-workspace/lib/src/network.rs) until Week 6.

---

## What the tests check

Running `cargo test` in [`assignment/tests/`](assignment/tests/) loads **your** `cohort-workspace/lib` and checks:

- `Hash::hash` is deterministic and input-sensitive
- `Hash::matches_target` works for an easy target (`U256::MAX`)
- Sign → verify round-trip succeeds
- Tampered messages fail verification
- `Block`, `BlockHeader`, `Transaction`, and `Blockchain::new()` construct without errors

See [`assignment/tests/tests/week4_lib.rs`](assignment/tests/tests/week4_lib.rs) for the exact assertions.

---

## In-class exercises

### IC4.1 — Hash via crate (25 min)

Implement `Hash::hash()` using `sha256::digest` + hex decode (pp. 177–179).

### IC4.2 — matches_target (10 min)

Implement `Hash::matches_target(target: U256) -> bool` (p. 179).

### IC4.3 — Sign & verify (20 min)

Generate a secp256k1 keypair; sign and verify; confirm tamper detection.

---

## Weekly assignment checklist

- [ ] Modules exported in `lib.rs`: `sha256`, `types`, `util`, `crypto`
- [ ] `Hash::hash<T: Serialize>` — CBOR serialize, then hash with the `sha256` crate (not a hand-rolled implementation)
- [ ] `Hash::matches_target` — compare `U256` values correctly
- [ ] ECDSA keygen, sign, verify with `k256` + `ecdsa`
- [ ] Core types (`Block`, `Transaction`, …) compile and construct
- [ ] `cargo test` in `week-4/assignment/tests` passes
- [ ] `cargo clippy` clean on `lib` (see checklist for flags)

Full submission details: [`assignment/checklist.md`](assignment/checklist.md)  
Concept review: [`knowledge-check.md`](knowledge-check.md)

---

## Rubric (100 pts)

| Criterion | Points |
|---|---|
| Types | 25 |
| Hash/crypto | 30 |
| Errors | 25 |
| Layout | 10 |
| Tests | 10 |
