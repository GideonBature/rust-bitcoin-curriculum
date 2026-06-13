# Capstone Demo Checklist

Run from **`exercises/cohort-workspace/`** before Demo Day. Check each box.

## Environment

- [ ] README instructions work on a clean machine (or document assumptions)
- [ ] All four crates build:

```bash
cd exercises/cohort-workspace && cargo build --release
```

Automated checks:

```bash
cd exercises/week-8/assignment/tests && cargo test
```

## Scenario script

```text
Terminal 1: node A (port 9000)
Terminal 2: node B (port 9001, peer 9000)
Terminal 3: miner → node A
Terminal 4: wallet Alice → send to Bob
Terminal 5: wallet Bob → check balance
(miner runs until block includes tx)
Alice + Bob balances updated
```

## Record

- [ ] Screen recording shows all terminals OR single scripted demo
- [ ] Block height increases after tx
- [ ] Receiver can spend received funds (second tx)

## Submit links

- Demo video: _______________
- Repo: _______________
- Architecture doc: _______________
- Reflection: _______________
