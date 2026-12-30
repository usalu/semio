#!/bin/sh
# 🧪️ Runs the TypeScript side of EN 1991 one suite after another: SQLite snapshot, wire twins, mutation-aggregate laws, edit rules, schema sync, schema twins. Start it from the repo root through `repo capacity run`; one log per suite in 🗑️generated. Arguments: names of the suites to run (default: all).
T=$(cd "$(dirname "$0")" && pwd); O="$T/🗑️generated"; P="✏️s/🔌️plugins/📕️norm/🧪️tests"; N="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991"
BUN="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
WANTED=" $* "
step() { name=$1; shift; case "$WANTED" in "  "|*" $name "*) ;; *) return 0 ;; esac; "$@" > "$O/en1991-ts-$name.txt" 2>&1; echo "$name exit $? | $(grep -aE '^ *[0-9]+ (pass|fail)$' "$O/en1991-ts-$name.txt" | tr '\n' ' ')"; }
step sqlite "$BUN" test "./$N/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"
step wire "$BUN" test "./$P/🧪️wire-twins/🟦️.ts" -t en1991
step edit-rules "$BUN" test "./$P/🔮️edit-rules/🟦️.ts" -t en1991
step aggregate "$BUN" "$T/en1991-aggregate-laws.ts" "norm mutation aggregates"
step sync .venv/bin/python -I "$P/🧬️schema-sync/🐍️check.py" --artifact en1991
step twins repo schema twins check --under "$N" --explain
