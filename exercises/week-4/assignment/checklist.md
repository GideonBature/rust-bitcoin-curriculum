# Week 4 Submission Checklist

Work in **`exercises/cohort-workspace/lib/`**. Run Week 4 tests from the test crate (they import your `lib` automatically).

```bash
cd exercises/cohort-workspace/lib && cargo clippy -- -D warnings
cd exercises/week-4/assignment/tests && cargo test
```

## Required

- [ ] `pub mod sha256; pub mod types; pub mod util; pub mod crypto;` in `lib.rs`
- [ ] `Hash::hash<T: Serialize>(data: &T)` uses CBOR + `sha256::digest` (not hand-rolled SHA)
- [ ] `Hash::matches_target` compares `U256` values
- [ ] `PrivateKey` / `PublicKey` / `Signature` use k256 + ecdsa
- [ ] Sign + verify round-trip test passes
- [ ] Tampered message fails verification
- [ ] `BtcError` (or equivalent) covers ≥5 distinct failure modes
- [ ] Block/Transaction types compile with basic construction tests

## Paste for TA

```
Hash of "test": ____________________
Sign/verify test: PASS / FAIL
cargo test: ___ passed
```
