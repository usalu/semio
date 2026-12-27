#!/bin/sh
# 🧪️ Runs the tests of one crate of crates-day-stage at a time, niced, noting the landing's last gate before each.
cd /Users/ueli/Documents/semio || exit 2
T="$(dirname "$0")"; W="$T/🗑️generated/day-1226/crates"
for crate in semio-framework-capacity-sampling semio-framework-capacity-ledger semio-framework-repo-graph-producer; do
  echo "$(date +%T) $crate; landing: $(grep -E '^Gate ' "$T/🗑️generated/day-1226/land-5a5-1.log" | tail -1)"
  nice repo stage cargo "$HOME/.local/share/semio/crates-day-stage" --store=shared --configuration=prototype --language=en -- test --no-fail-fast --jobs 1 -p "$crate" -- --test-threads=1 > "$W/stage-test-$crate.log" 2>&1
  echo "$(date +%T) $crate exit $?"
done
