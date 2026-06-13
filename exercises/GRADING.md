# Automated grading with CI

## Recommendation

**Use CI for mechanical checks; keep human/TA review for everything else.**

CI is ideal for this cohort because most weeks end in code with clear pass/fail tests. It gives learners fast feedback and lets TAs focus on concepts, code review, and demos.

CI should **not** be the only grade. It cannot assess:

- Whitepaper write-up quality (Week 1) — only structure/length automatically
- Live class participation and peer review
- Demo Day presentations (Week 8)
- Architecture and reflection *quality* (only minimum completeness via tests)

## What CI runs

Each week has:

```
week-N/
  assignment/
    starter/     # learner code (Week 2+ Bitcoin project: cohort-workspace/)
    tests/       # integration tests (except Week 0, 3 where tests live in starter)
```

Run locally:

```bash
chmod +x exercises/run-week.sh
./exercises/run-week.sh 4    # one week
```

GitHub Actions workflow `.github/workflows/exercises.yml` runs weeks 0–8 on push.

## Suggested grade split

| Layer | Weight | Tool |
|---|---|---|
| CI tests pass | ~35% of assignment portion | `run-week.sh` / GitHub Actions |
| TA manual review | ~40% | Rubric in CURRICULUM.md |
| Participation / peer review | 15% | Manual |
| Knowledge checks | 10% | LMS / manual |

## Expected learner flow

1. Edit files in `assignment/starter/` (or `cohort-workspace/` for the Bitcoin project, Weeks 2–8)
2. Run `./exercises/run-week.sh N` until green
3. Open PR — CI confirms
4. TA reviews diff + non-automated criteria

## Starter failures are normal

Tests **fail on purpose** until implementations are complete. Week 0 and workspace `cargo check` should pass early; Weeks 4–8 tests fail until learners implement the book's steps.

## For TAs

- Tag learner PR with week label; CI status = first gate
- Do not merge TA reference solutions into learner branches before deadline
- Optional: require CI green before accepting assignment submission
