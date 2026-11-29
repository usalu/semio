#!/bin/sh
# H217: prove the staged derive change in a standalone scratch workspace (no repo workspace lease, own target dir).
set -u
S="$(cd "$(dirname "$0")" && pwd)"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
CARGO=/Users/ueli/.local/bin/cargo
export RUSTUP_TOOLCHAIN=nightly-2026-07-20 CARGO_TARGET_DIR="$SP/H217/target"
python3 "$S/setup.py" || exit 1
cd "$SP/H217/ws" || exit 1
nice -n 10 "$CARGO" test --offline -j 2 -p h217-laws
for f in pos-attr pos-no-hot neg-missing neg-bare; do
  echo "=== $f"
  (cd "fixtures/$f" && nice -n 10 "$CARGO" check --offline -j 2 2>&1 | grep -E "^error|^warning: unused|Finished" )
done
cd /Users/ueli/Documents/semio && git -c core.quotepath=off grep -l -E "derive\(.*Mutations" -- '*.rs' > "$SP/H217/aggregates.txt"
cd "$SP/H217/ws" && nice -n 10 "$CARGO" run --offline -j 2 --release -p h217-laws --example scan -- /Users/ueli/Documents/semio ../aggregates.txt
rm -rf "$SP/H217/target"
