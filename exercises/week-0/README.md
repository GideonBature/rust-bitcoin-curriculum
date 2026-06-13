# Week 0 — Environment Setup (Optional)

**Book:** Prelude pp. 14–16, *Setting Up* pp. 47–55  
**Gate:** `cargo test` in `assignment/starter/setup-check/` passes; you can explain `cargo build` and `cargo run`.

## Exercises

### E0.1 — Install toolchain
Install rustup, stable toolchain, and components: `rustfmt`, `clippy`.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup component add rustfmt clippy
rustc --version && cargo --version
```

### E0.2 — IDE setup
Install VS Code (or your editor) + [rust-analyzer](https://rust-analyzer.github.io/). Open a `.rs` file and confirm autocomplete works.

### E0.3 — Verify the cohort workspace
From this repository, confirm the **starter project** (not the book’s finished reference) compiles:

```bash
cd exercises/cohort-workspace
cargo check
```

This is the codebase you will build on from Week 2 onward. Week 0 only checks that your toolchain can compile it — you do not need to understand the code yet.

> **Do not clone the book reference repo yet.** [build-bitcoin-in-rust](https://github.com/braiins/build-bitcoin-in-rust) is the author’s completed solution. Use it from Week 4+ only *after* you have tried the exercise yourself (see `CURRICULUM.md` resources).

### E0.4 — Rustlings warm-up
Install and run [Rustlings](https://github.com/rust-lang/rustlings) — interactive Rust exercises in your terminal:

```bash
cargo install rustlings
rustlings watch
```

Complete these sections (first ~30 exercises):
- `intro1`–`intro5`
- `variables1`–`variables6`
- `functions1`–`functions5`
- `if` sections
- `primitive_types` sections

### E0.5 — Cargo vocabulary
In your own words (5 sentences max), explain:
1. What `rustc` does
2. What `cargo build` does
3. What `cargo run` does
4. What `cargo test` does
5. What a *crate* is

## Submission
- Post answers to **E0.5** in the cohort channel or LMS.
- Screenshot of successful `cargo check` from **E0.3** (cohort workspace).

## Automated check
```bash
cd exercises/week-0/assignment/starter/setup-check
cargo test
```

See [knowledge-check.md](knowledge-check.md) for self-assessment questions.
