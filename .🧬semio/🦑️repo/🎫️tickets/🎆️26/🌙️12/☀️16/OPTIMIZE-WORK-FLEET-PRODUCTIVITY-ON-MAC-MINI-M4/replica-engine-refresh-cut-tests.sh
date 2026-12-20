cd /Users/ueli/Documents/semio
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
n=0; : > "$T/🗑️generated/tests-$1.txt"
for c in "$R/⚙️engine" "$R/🏃️daemon" "$R/../🎣️tiers" "${@:2}"; do
  n=$((n+1))
  (cd "$c/📦️packages/🦀️rust" && timeout -s KILL 2400 cargo test --offline --no-fail-fast > "$T/🗑️generated/raw-$1-$n.txt" 2>&1)
  echo "=== $c: $(grep -E '^(test result|error(\[|:))|Running' "$T/🗑️generated/raw-$1-$n.txt" | head -30 | tr '\n' ';')" >> "$T/🗑️generated/tests-$1.txt"
done
echo done >> "$T/🗑️generated/tests-$1.txt"
