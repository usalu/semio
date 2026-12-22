#!/bin/bash
# 🎣️ Reruns tiers and the engine parts that read its schema after the tiers schema was put back to the tested version.
cd /Users/ueli/Documents/semio || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
M=🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree; L=${1:-/tmp/tiers-restore}; mkdir -p "$L"
timeout 2400 cargo check --locked --offline -p semio-framework-repo-cli --lib --bins > "$L/cli.log" 2>&1; echo "$(date +%T) cli check rc=$?"
for c in "🎣️tiers" "🔁️replica/🔄️engine-refresh"; do m="$M/$c/📦️packages/🦀️rust/Cargo.toml"; n=$(echo "$c" | tr -c 'a-z\n' '_' | tail -c 20)
 timeout 3000 cargo test --offline --no-fail-fast --manifest-path "$m" > "$L/$n.log" 2>&1; echo "$(date +%T) cargo $c rc=$? $(grep -E '^test result' "$L/$n.log" | awk '{p+=$4;f+=$6} END {print p" pass "f" fail"}') $(grep -E '^test .* FAILED$' "$L/$n.log" | head -3 | tr '\n' ' ')"; done
for f in "🎣️tiers/🧪️tests/🟦️.ts" "🔁️replica/🧪️tests/🟦️.ts" "🔁️replica/🧪️tests/🕳️blind-puts.ts" "🔁️replica/🧪️tests/🧩️kept-clash.ts" "🔁️replica/🧪️tests/🧬️replay-history.ts" "🔁️replica/🧪️tests/🛡️base-guard.ts"; do
 timeout -s KILL 900 $B test --timeout 120000 "./$M/$f" > "$L/bun.log" 2>&1 </dev/null; echo "$(date +%T) bun $f rc=$? $(grep -E '^ *[0-9]+ (pass|fail)' "$L/bun.log" | tr -s ' \n' ' ') $(grep -E '^\(fail\)' "$L/bun.log" | head -2 | cut -c1-110 | tr '\n' ' ')"; done
python3 "$M/🎣️tiers/🧪️tests/🐍️.py" 2>&1 | tail -1
echo "$(date +%T) done"
