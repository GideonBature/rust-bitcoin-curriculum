# Week 5 Integration Demo Script

Run from **`exercises/cohort-workspace/`** after completing the assignment:

```bash
cd exercises/cohort-workspace

# 1. Generate keys / genesis data (adjust to your binary names)
cargo run --release --bin block_gen -- -o /tmp/chain.cbor
# or build 5 blocks programmatically

# 2. Print chain
cargo run --release --bin block_print -- /tmp/chain.cbor

# 3. Print UTXO set (if separate command, or included in block_print)
```

Automated checks (run separately):

```bash
cd exercises/week-5/assignment/tests && cargo test
```

## Submit to TA

1. `chain-demo.log` — terminal output showing ≥5 blocks
2. UTXO listing after block 5
3. One line showing invalid block rejection (test output or manual run)

## TA integration checks

- [ ] Chain validates from genesis
- [ ] Duplicate spend rejected
- [ ] Difficulty adjusts per book rules
- [ ] Reload from CBOR matches in-memory state
