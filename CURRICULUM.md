# Bitshala Fellowship — Rust Cohort Curriculum

**Teaching Assistant Application · 8-Week Cohort**

Based on *Building Bitcoin in Rust* by Lukáš Hozda (Braiins, 2024) · [Book](https://braiins.com/books/building-bitcoin-in-rust) · [Source](https://github.com/braiins/build-bitcoin-in-rust)

| Duration | Format | Audience |
|---|---|---|
| 8 weeks | 1 live class/week (~2.5 hrs) + 8–12 hrs homework | Developers new to Rust; no prior Bitcoin knowledge required |

**Outcome:** Learners build a toy Bitcoin ecosystem — shared `lib` crate, CPU miner, node, and CLI wallet — then demo the full transaction lifecycle.

**Weekly rhythm:** Pre-class reading → live class (concept, demo, exercises) → assignment → peer review → knowledge check.

**Rust beginners:** Optional Week 0 (setup + Rustlings). Checkpoint after Week 3 before starting the library (book p. 157). Pair programming Weeks 2–3.

---

## Prerequisites

| Skill | Level |
|---|---|
| Programming (any language) | Intermediate |
| Command line (git, cargo) | Comfortable |
| Rust / Bitcoin | Not required |

---

## Book-to-Week Mapping

Verified against the 419-page PDF edition.

| Week | Book Section | Pages | Build Target |
|---|---|---|---|
| 0 | Prelude, *Setting Up* (install) | 11–18, 47–55 | Environment |
| 1 | *Introduction*, *Analyzing the Whitepaper* | 19–45 | Theory + component map |
| 2 | *Setting Up*, *Rust: The First Contact* | 46–89 | Workspace + ownership |
| 3 | *Taming Rust*, *Keeping Rust Cultured* | 93–156 | Rust fundamentals |
| 4 | *Implementing a Bitcoin Library* (pt. 1) | 157–215 | `lib`: types, Hash, crypto, errors |
| 5 | *Implementing a Bitcoin Library* (pt. 2) | 216–273 | `lib`: mining, UTXO, CBOR, utilities |
| 6 | *Creating a CPU Miner* | 274–308 | `miner` (offline, then async/Tokio) |
| 7 | *Building a Bitcoin Node* | 309–337 | `node` |
| 8 | *Making a CLI/TUI Wallet*, *Conclusion* | 338–419 | `wallet` + capstone demo |

**Pacing notes:** Whitepaper comes before Rust setup (book order). Library is 117 pages — split Weeks 4–5. `Hash` wraps the `sha256` crate (pp. 176–180); crypto uses `ecdsa` + `k256`. Miner is offline first (no node yet). Wallet CLI required; TUI stretch.

---

## Assessment

| Component | Weight |
|---|---|
| Weekly assignments (W1–W7) | 45% |
| Participation & peer review | 15% |
| Knowledge checks | 10% |
| Capstone (W8) | 25% |
| Reflective essay | 5% |

**Pass:** 60% overall, all assignments submitted, working capstone (2 nodes, miner, wallet, end-to-end tx).

---

## TA Responsibilities

- **Pre-cohort:** Starter repo, CI (rustfmt/clippy), Week 0 onboarding, learner survey
- **During:** Lead weekly class, grade within 48 hrs, 2 hrs office hours/week, peer review matching
- **Post-cohort:** Final feedback, exit interviews, cohort retrospective, next-step recommendations (rust-bitcoin, open source)

---

## Week 0 — Setup (Optional)

**Read:** Prelude pp. 14–16, *Setting Up* pp. 47–55

- Install rustup, VS Code + rust-analyzer; verify [cohort-workspace](exercises/cohort-workspace/) with `cargo check`
- [Rustlings](https://github.com/rust-lang/rustlings): `intro` through `primitive_types` (~30 exercises)
- **Gate:** Week 0 `setup-check` tests pass; explain `cargo build` / `cargo run`

---

## Week 1 — Bitcoin Theory

**Read:** pp. 19–45 · **Milestone:** Whitepaper mapped to `lib`, `miner`, `node`, `wallet`

**Class:** Book goals (p. 16); whitepaper walkthrough; each learner presents one subsection (pp. 26–42).

**Assignment:**
- 1–2 page write-up on assigned whitepaper section
- Diagram linking whitepaper concepts to future code modules

**Assessment:** Write-up (40) · Diagram (30) · Reading notes (20) · Presentation (10)

---

## Week 2 — Setup & First Contact

**Read:** pp. 46–89 · **Milestone:** 4-crate workspace; ownership understood

**Class:** Workspace setup (pp. 65–66); book's extended ownership example (pp. 77–88); Cargo workflow.

**Assignment:**
- Scaffold `lib`, `miner`, `node`, `wallet` workspace
- Ownership demo: move, borrow, Copy types, one explained compiler error

**Assessment:** Workspace (35) · Ownership code (35) · Cargo docs (20) · CI clean (10)

---

## Week 3 — Taming Rust

**Read:** pp. 93–156 · **Milestone:** Rust fundamentals solid — **no library code yet**

**Class:** Strings, lifetimes, traits, pattern matching, iterators, rustfmt/clippy.

**Assignment:** Small Rust kata — structs/enums, `Option`/`Result`/`?`, iterators, clippy-clean.

**Checkpoint:** ≥70% on knowledge check + assignment submitted → unlock Week 4.

**Assessment:** Types/traits (30) · Errors (25) · Iterators (25) · Linting (20)

---

## Week 4 — Library Part I

**Read:** pp. 157–215 · **Milestone:** Types, `Hash`, crypto, errors

**Class:** Module layout; `U256`; `Hash` via `sha256` crate; ECDSA via `k256`/`ecdsa`; error enums.

**Assignment:**
- Modules: `sha256`, `types`, `util`, `crypto`
- Types: `Block`, `Transaction`, `Blockchain` stubs
- `Hash::hash`, `matches_target`, sign/verify; btclib error type

**Assessment:** Types (25) · Hash/crypto (30) · Errors (25) · Layout (10) · Tests (10)

---

## Week 5 — Library Part II

**Read:** pp. 216–273 · **Milestone:** Complete `lib` crate

**Class:** UTXO, mempool, difficulty, `add_block`, CBOR serialization.

**Assignment:**
- Mining + difficulty adjustment
- Blockchain validation, UTXO, mempool
- Submodule refactor; `Saveable`; utility binaries (`block_gen`, `tx_gen`, etc.)
- Demo: 5-block chain + UTXO printout

**Gate:** TA integration check before Week 6.

**Assessment:** Mining (25) · Validation (25) · UTXO/mempool (25) · Serialization (15) · Utilities (10)

---

## Week 6 — CPU Miner

**Read:** pp. 274–308 · **Milestone:** Offline + networked miner (mock node)

**Class:** Offline miner first; lazy futures (pp. 282–283); Tokio; length-prefixed CBOR messages.

**Assignment:**
- Offline miner with CLI args
- Networked miner connecting to TA mock node
- Short write-up on Rust lazy futures

**Assessment:** Offline (30) · Protocol (25) · Networked (30) · Write-up (15)

---

## Week 7 — Node

**Read:** pp. 309–337 · **Milestone:** Node accepts miner; syncs with peers

**Class:** Shared state (`DashMap`/`RwLock`); discovery; sync; message dispatch.

**Assignment:**
- CLI: port, peers, blockchain file
- Peer discovery, sync, handler module, block templates
- Demo video: miner + node integration

**Assessment:** Miner integration (30) · Sync (25) · Dispatch (25) · Stability (10) · Demo (10)

---

## Week 8 — Wallet & Capstone

**Read:** pp. 338–419 (start wallet reading during Week 7) · **Milestone:** Full ecosystem demo

**Class:** CLI wallet (Core-UI split); integration debugging; Demo Day (5 min per learner).

**Capstone — must demonstrate:**
1. Two nodes syncing
2. Miner including transactions in blocks
3. Two wallets exchanging value
4. Full lifecycle: create → mempool → mine → confirm → spend

**Deliverables:** Architecture doc · Demo · README · 500-word reflection

**Assessment:** System (40) · Doc (20) · Demo (20) · Code/README (10) · Reflection (10)

**Stretch:** TUI (pp. 365–406), multi-threaded mining, rust-bitcoin comparison

---

## Resources

- *Building Bitcoin in Rust* (primary)
- [Rust Book](https://doc.rust-lang.org/book/) · [Rustlings](https://github.com/rust-lang/rustlings) · [Tokio tutorial](https://tokio.rs/tokio/tutorial)
- [build-bitcoin-in-rust](https://github.com/braiins/build-bitcoin-in-rust) (reference after attempting yourself)

## Weekly exercises

Starters, tests, and CI: [exercises/](exercises/) · run `./exercises/run-week.sh N` · see [exercises/GRADING.md](exercises/GRADING.md)