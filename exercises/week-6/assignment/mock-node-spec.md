# Mock Node Specification (Week 6 Testing)

The TA provides a minimal TCP server for Week 6 before the real node exists (book p. ~274).

## Behavior

| Step | Direction | Payload |
|---|---|---|
| 1 | Server → Miner | `Message::BlockTemplate(template)` framed |
| 2 | Miner → Server | `Message::SubmitBlock(header_or_block)` framed |

## CLI (TA binary example)

```bash
cargo run --bin mock-node -- --port 9001 --template /tmp/template.cbor
```

## Miner CLI (your submission)

Run from **`exercises/cohort-workspace/`**:

```bash
cd exercises/cohort-workspace
cargo run --release --bin miner -- \
  --address 127.0.0.1:9001 \
  --step 1
```

## Acceptance

- [ ] Miner connects without panic
- [ ] Miner receives template
- [ ] Miner submits solution that passes `matches_target`
- [ ] Server logs accepted block hash

## Offline mode (separate binary or flag)

```bash
cargo run --release --bin miner -- \
  --template /tmp/template.cbor \
  --offline \
  --step 1000
```

Print mined nonce + hash to stdout.
