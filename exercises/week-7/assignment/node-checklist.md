# Week 7 Node Checklist

Work in **`exercises/cohort-workspace/node/`**. Verify with Week 7 tests:

```bash
cd exercises/week-7/assignment/tests && cargo test
```

## Startup

- [ ] `cargo run --manifest-path exercises/cohort-workspace/Cargo.toml --bin node -- --port 9000 --blockchain-file ./chain.cbor`
- [ ] Second instance on `--port 9001` with peer `127.0.0.1:9000`
- [ ] Chains converge to same height

## Miner integration

- [ ] Node serves block template on request
- [ ] Node accepts valid mined block
- [ ] Node rejects invalid block with log/error (not panic)
- [ ] UTXO updated after accept

## Concurrency sanity

- [ ] No deadlock when miner + peer sync run together
- [ ] No `.await` while holding `RwLock` write guard

## Submit

- Demo video link
- `node-demo.log` with timestamps: sync height, mined block hash
