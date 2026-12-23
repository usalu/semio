#!/bin/sh
# 🧊️ Refreshes the overlay of a stage from the live tree for pinned runs: refuses while the XLSX closure misses a source, repairs the lock, carries the stage over, syncs, then checks the overlay itself. Usage: refresh-overlay.sh <stage>
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../.." && pwd)
stage=$1
lock="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock"
out="$here/🗑️generated"
cd "$root" || exit 2
repo tools exec --light bun -- "$here/rust-source-check.ts" --production --require=xlsx > "$out/source-check.txt" 2>&1
code=$?
if [ $code -ne 0 ]; then grep -E '^\[[a-z,]*xlsx' "$out/source-check.txt"; echo "REFUSED: the XLSX closure misses sources (exit $code)"; exit 3; fi
.venv/bin/python -I "$here/repair-locks.py" --write "$lock" | tail -1
.venv/bin/python -I "$here/rebase-stage.py" "$stage" --write | grep -v NOBASE
if [ -d "$stage/conflicts" ] && [ -n "$(find "$stage/conflicts" -type f -name '*.rs' -o -type f -name '*.toml' -o -type f -name '*.lock' | head -1)" ]; then echo "REFUSED: open conflicts in $stage/conflicts"; exit 4; fi
SEMIO_LANGUAGE=en repo stage cargo "$stage" --store=shared --configuration=prototype -- metadata --no-deps --format-version 1 --offline --manifest-path "${lock%/*}/Cargo.toml" > "$out/overlay-metadata.json" 2> "$out/overlay-sync.txt" || { tail -5 "$out/overlay-sync.txt"; exit 5; }
echo "SYNCED $(date +%T)"
