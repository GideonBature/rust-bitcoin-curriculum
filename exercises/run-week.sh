#!/usr/bin/env bash
# Run automated checks for a cohort week (0–8).
set -uo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
WEEK="${1:?Usage: ./run-week.sh <0-8>}"
FAILED=0

run_cargo_test() {
  local dir="$1"
  echo "==> cargo test in $dir"
  if ! (cd "$dir" && cargo test --quiet); then
    FAILED=1
  fi
}

case "$WEEK" in
  0) run_cargo_test "$ROOT/week-0/assignment/starter/setup-check" ;;
  1) run_cargo_test "$ROOT/week-1/assignment/tests" ;;
  2)
    run_cargo_test "$ROOT/week-2/assignment/tests"
    run_cargo_test "$ROOT/week-2/assignment/starter/ownership-demo"
    ;;
  3) run_cargo_test "$ROOT/week-3/assignment/starter/rust-kata" ;;
  4|5|6|7|8) run_cargo_test "$ROOT/week-${WEEK}/assignment/tests" ;;
  *)
    echo "Invalid week: $WEEK (use 0-8)"
    exit 1
    ;;
esac

if [[ "$FAILED" -eq 1 ]]; then
  echo "Week $WEEK: some tests failed (expected until assignments are complete)."
  exit 1
fi

echo "Week $WEEK: all checks passed."
