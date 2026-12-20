#!/bin/bash
# 🧪️ The complete rerun on the live tree before the capture: CLI check, the Rust crates of the replica closure and the JS replica files; prints one line per suite.
cd /Users/ueli/Documents/semio || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
M=🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree
L=${1:-/tmp/final-live}; mkdir -p "$L"
echo "$(date +%T) start"; for f in $(cd $M && git --no-optional-locks ls-files -co --exclude-standard -- '*.rs' '*.toml' '*.json' '*.ts' | head -0); do :; done
timeout 2400 cargo check --locked --offline -p semio-framework-repo-cli --lib --bins > "$L/cli.log" 2>&1; echo "$(date +%T) cli check rc=$?"
for c in "🌿️git" "🎣️tiers" "🔁️replica/🔒️lock" "🔁️replica/📣️conflicts" "🗜️compaction" "🔁️replica/🏃️daemon" "🔁️replica/⚙️engine"; do
  m="$M/$c/📦️packages/🦀️rust/Cargo.toml"; [ -f "$m" ] || { echo "no manifest $c"; continue; }
  n=$(echo "$c" | tr -c 'a-z\n' '_' | tail -c 30)
  timeout 3000 cargo test --offline --no-fail-fast --manifest-path "$m" > "$L/$n.log" 2>&1; rc=$?
  echo "$(date +%T) cargo $c rc=$rc $(grep -E '^test result' "$L/$n.log" | awk '{p+=$4;f+=$6;i+=$8} END {print p" pass "f" fail "i" ignored"}') $(grep -E '^test .* FAILED$|KNOWN FAILURE' "$L/$n.log" | head -4 | tr '\n' ' ')"
done
for f in 🧪️tests/🟦️.ts 🧪️tests/🛡️base-guard.ts 🧪️tests/🧩️kept-clash.ts 🧪️tests/🧬️replay-history.ts 🧪️tests/🧱️publish-base.ts 🧪️tests/🚧️queued-publish.ts 🧪️tests/🕳️blind-puts.ts 🧪️tests/🔒️conflict-holds.ts 🧪️tests/🔏️held-rebuild.ts 🧪️tests/🧓️stale-ring.ts 🧪️tests/🔇️sync-switch.ts 🧪️tests/🧬️held-ancestor.ts 🧪️tests/🪞️echo-revert.ts 📣️conflicts/🧪️tests/🟦️.ts; do
  p="./$M/🔁️replica/$f"; [ -f "$p" ] || { echo "missing $f"; continue; }
  timeout -s KILL 900 $B test --timeout 120000 "$p" > "$L/bun.log" 2>&1 </dev/null; echo "$(date +%T) bun $f rc=$? $(grep -E '^ *[0-9]+ (pass|fail)' "$L/bun.log" | tr -s ' \n' ' ') $(grep -E '^\(fail\)' "$L/bun.log" | head -2 | cut -c1-120 | tr '\n' ' ')"
done
timeout -s KILL 900 $B test --timeout 120000 "./$M/🎣️tiers/🧪️tests/🟦️.ts" > "$L/bun.log" 2>&1 </dev/null; echo "$(date +%T) bun tiers rc=$? $(grep -E '^ *[0-9]+ (pass|fail)' "$L/bun.log" | tr -s ' \n' ' ')"
python3 "$M/🎣️tiers/🧪️tests/🐍️.py" 2>&1 | tail -1
echo "$(date +%T) done"
