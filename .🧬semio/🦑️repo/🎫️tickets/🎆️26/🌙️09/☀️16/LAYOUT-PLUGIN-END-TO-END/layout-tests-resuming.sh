#!/bin/sh
# 🔁️ Runs `repo cargo test` for Layout and starts it afresh when its retry round loses the memory grant.
# usage: layout-tests-resuming.sh LOG cargo-test-args...
log="$1"; shift
for round in 1 2 3 4 5 6 7 8 9 10; do
  repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --manifest-path "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml" "$@" > "$log" 2>&1 &
  run=$!
  lost=0
  while kill -0 $run 2>/dev/null; do
    sleep 10
    if grep -q "The parent capacity grant is not in the ledger" "$log"; then
      lost=1; kill -TERM $run; pkill -TERM -P $run; pkill -TERM -f "test --no-fail-fast --manifest-path .*📏️layout/Cargo.toml"; sleep 15; break
    fi
  done
  wait $run; code=$?
  echo "round $round exit $code lost $lost compiled $(grep -c Compiling "$log")"
  [ $lost = 1 ] || exit $code
done
