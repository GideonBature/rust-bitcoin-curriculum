# Week 8 — CLI Wallet Checklist

**Book pp. 338–364** · Work in **`exercises/cohort-workspace/wallet/`**

```bash
cd exercises/cohort-workspace && cargo build --bin wallet
cd exercises/week-8/assignment/tests && cargo test
```
- [ ] `Core` struct separate from CLI argument parsing
- [ ] Subcommands: at minimum `new-key`, `balance`, `send` (names may vary)
- [ ] Loads config (node URL, key path)
- [ ] Fetches UTXOs or balance from node
- [ ] Coin selection + change output
- [ ] Signs all inputs
- [ ] Submits tx to node; user sees tx id or confirmation message

## Manual test

```bash
# wallet A: send 10 to B's pubkey/address
# verify B balance increases after mine
# verify A can still spend change
```

## Stretch: TUI (pp. 365–406)

- [ ] cursive UI shows balance
- [ ] Background task updates from node
- [ ] Can send from TUI
