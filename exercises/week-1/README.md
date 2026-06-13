# Week 1 — Bitcoin Theory

**Book:** pp. 19–45  
**Milestone:** Whitepaper mapped to `lib`, `miner`, `node`, `wallet`

## In-Class Exercises

### IC1.1 — Component map (pairs, 15 min)

Draw how these whitepaper ideas map to future crates:

- Transactions → ?
- Timestamp Server → ?
- Proof-of-Work → ?
- Network → ?

### IC1.2 — PoW intuition (individual, 10 min)

If a hash must be below target `0x0000FFFF...`, why does increasing the nonce eventually find a match?

### IC1.3 — Section expert (presentations, 2 min each)

Each learner presents their assigned whitepaper subsection (see [whitepaper-sections.md](whitepaper-sections.md)).

## Weekly Assignment

Edit markdown in [assignment/starter/submission/](assignment/starter/submission/):

1. **Write-up (1–2 pages)** — `writeup.md` (see [writeup-template.md](assignment/writeup-template.md))
2. **Component map** — `component-map.md` (see [component-map-template.md](assignment/component-map-template.md))
3. **Reading notes** — `reading-notes.md` (Introduction, pp. 19–24)

**No learner Rust code this week.** Automated checks live in [assignment/tests/](assignment/tests/) (same layout as other weeks); run:

```bash
cd exercises/week-1/assignment/tests && cargo test
```

## Rubric (100 pts)


| Criterion             | Points |
| --------------------- | ------ |
| Write-up accuracy     | 40     |
| Component diagram     | 30     |
| Reading notes         | 20     |
| In-class presentation | 10     |


See [knowledge-check.md](knowledge-check.md).