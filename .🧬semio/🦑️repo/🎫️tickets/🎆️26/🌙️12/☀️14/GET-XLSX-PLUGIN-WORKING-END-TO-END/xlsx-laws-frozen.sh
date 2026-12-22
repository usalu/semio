#!/bin/sh
# 🧊️ Runs XLSX law targets in one Cargo call on the frozen overlay of a stage, so edits of other workers cannot land mid-build. Usage: xlsx-laws-frozen.sh <name> <stage> <cargo test arguments...>
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../.." && pwd)
out="$here/🗑️generated"
name=$1; stage=$2; shift 2
workspace="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
mkdir -p "$out"
cd "$root" || exit 2
for attempt in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
  repo tools exec --light bun -- "$here/rust-source-check.ts" --production --require=xlsx > "$out/source-check.txt" 2>&1 && break
  echo "SOURCE incomplete, attempt $attempt $(date +%T)" | tee -a "$out/laws-status.txt"
  sleep 30
done
.venv/bin/python -I "$here/repair-locks.py" --write "$workspace/Cargo.lock" >> "$out/laws-locks.txt" 2>&1
echo "SUITE $name START $(date +%T) disk $(df -g "$root" | awk 'NR==2{print $4}')GiB" | tee -a "$out/laws-status.txt"
repo stage cargo "$stage" --store=shared --configuration=prototype -- test --manifest-path "$workspace/Cargo.toml" --locked --offline --no-fail-fast "$@" > "$out/laws-$name.log" 2>&1
code=$?
echo "SUITE $name EXIT $code $(date +%T)" | tee -a "$out/laws-status.txt"
echo "SUITES DONE $(date +%T)" | tee -a "$out/laws-status.txt"
exit $code
