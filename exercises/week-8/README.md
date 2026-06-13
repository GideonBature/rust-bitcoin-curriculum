# Week 8 — Wallet & Capstone

**Book:** pp. 338–419  
**Milestone:** Full ecosystem demo — wallet + capstone

---

## Start here

This week you implement the **`wallet` crate**, polish the **full workspace**, and submit **written deliverables**. Most code lives in the shared workspace; some submission files live here in `week-8/`.

| What | Where |
|---|---|
| **Wallet library + CLI** | [`exercises/cohort-workspace/wallet/`](../../cohort-workspace/wallet/) |
| **Full project (all crates)** | [`exercises/cohort-workspace/`](../../cohort-workspace/) |
| **This week's instructions** | You are reading them — this file |
| **Automated checks** | [`assignment/tests/`](assignment/tests/) |
| **Written submissions** | [`assignment/starter/submission/`](assignment/starter/submission/) |
| **Capstone checklist** | [`assignment/capstone-checklist.md`](assignment/capstone-checklist.md) |
| **Wallet checklist** | [`assignment/wallet-checklist.md`](assignment/wallet-checklist.md) |

**Prerequisite:** Weeks 4–7 complete — `lib`, `miner`, and `node` must work together.

---

## What to do (step by step)

1. **Read** the book chapter (pp. 338–419): CLI wallet, Core/UI split, optional TUI.
2. **Open** [`exercises/cohort-workspace/wallet/`](../../cohort-workspace/wallet/).
3. **Search for `TODO Week 8`** in `wallet/src/lib.rs` and `wallet/src/main.rs`.
4. **Implement** `Core::balance_sats`, `Core::send`, then the wallet CLI (keygen, balance, send).
5. **Verify code**:

   ```bash
   cd exercises/week-8/assignment/tests && cargo test
   cd exercises/cohort-workspace && cargo build --release
   ```

6. **Fill in written deliverables** in [`assignment/starter/submission/`](assignment/starter/submission/):
   - [`architecture.md`](assignment/starter/submission/architecture.md)
   - [`reflection.md`](assignment/starter/submission/reflection.md)
   - [`demo-checklist.md`](assignment/starter/submission/demo-checklist.md)
7. **Run the capstone scenario** per [`assignment/capstone-checklist.md`](assignment/capstone-checklist.md).
8. **Demo Day:** 5-minute demo + Q&A.

---

## Where each piece goes

### Code (in `exercises/cohort-workspace/`)

| File | What you implement (Week 8) | Book ref |
|---|---|---|
| [`wallet/src/lib.rs`](../../cohort-workspace/wallet/src/lib.rs) | `Core::balance_sats`, `Core::send` — UTXO selection, change, signing | pp. 354+ |
| [`wallet/src/main.rs`](../../cohort-workspace/wallet/src/main.rs) | CLI wallet: generate/import keys, show balance, send tx, config file | pp. 338–364 |
| **Stretch:** TUI | Optional cursive UI (pp. 365–406) | pp. 365–406 |
| **Integration** | Ensure `node`, `miner`, `wallet`, and `lib` build and work end-to-end | — |

You will call into [`lib/`](../../cohort-workspace/lib/) for crypto, types, and transactions built in Weeks 4–5.

### Written deliverables (in `week-8/assignment/starter/submission/`)

| File | What to submit |
|---|---|
| [`architecture.md`](assignment/starter/submission/architecture.md) | 2–3 page system doc (use [`assignment/architecture-template.md`](assignment/architecture-template.md)) |
| [`reflection.md`](assignment/starter/submission/reflection.md) | ~500 word reflection (use [`assignment/reflection-template.md`](assignment/reflection-template.md)) |
| [`demo-checklist.md`](assignment/starter/submission/demo-checklist.md) | Capstone demo script + video link |

Templates live in [`assignment/`](assignment/); **edit the files in `starter/submission/`** — those are what CI reads.

---

## What the tests check

Running `cargo test` in [`assignment/tests/`](assignment/tests/) checks:

**Code** ([`week8_wallet.rs`](assignment/tests/tests/week8_wallet.rs)):

- `Core` constructs with a generated key
- `Core::send` builds a transaction successfully
- Full workspace builds in release (`cargo build --release` on all bins)

**Written submissions** ([`week8_submission.rs`](assignment/tests/tests/week8_submission.rs)):

- `architecture.md` contains required sections
- `reflection.md` meets minimum word count
- `demo-checklist.md` includes a demo video link

---

## Capstone requirements

Demonstrate all four:

1. [ ] Two nodes syncing
2. [ ] Miner including transactions in blocks
3. [ ] Two wallets exchanging value
4. [ ] Lifecycle: create → mempool → mine → confirm → spend

Scenario script: [`assignment/capstone-checklist.md`](assignment/capstone-checklist.md)

---

## In-class exercises

### IC8.1 — Core-UI split (20 min)

Sketch `Core` (keys, balance, build tx) vs CLI/TUI layer (pp. 354+).

### IC8.2 — Build & sign tx (25 min)

Select UTXOs, change output, sign inputs, print tx id.

### IC8.3 — Submit to node (15 min)

Broadcast tx; verify appears in mempool via node log or wallet balance.

### IC8.4 — Demo Day (40 min)

5-minute demo + 3-minute Q&A per learner.

---

## Weekly assignment checklist

**Wallet (required):**

- [ ] Generate/import keys
- [ ] Show balance from UTXO set
- [ ] Build, sign, send transaction
- [ ] Config file for node address + keys
- [ ] `Core` separate from CLI parsing

**Capstone:**

- [ ] All four crates build: `cargo build --release` from `cohort-workspace/`
- [ ] End-to-end scenario passes (see capstone checklist)
- [ ] Architecture doc submitted
- [ ] Demo recording or live Demo Day
- [ ] README with setup steps (repo root or workspace)
- [ ] Reflection (~500 words)
- [ ] `cargo test` in `week-8/assignment/tests` passes

Wallet details: [`assignment/wallet-checklist.md`](assignment/wallet-checklist.md)  
Capstone script: [`assignment/capstone-checklist.md`](assignment/capstone-checklist.md)  
Concept review: [`knowledge-check.md`](knowledge-check.md)

---

## Rubric (100 pts)

| Criterion | Points |
|---|---|
| End-to-end system | 40 |
| Architecture doc | 20 |
| Demo | 20 |
| README / code quality | 10 |
| Reflection | 10 |
