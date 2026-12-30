#!/bin/sh
# 🧪️ T26 on the fleet, one test file per run (test-file takes one path). Usage: sh kernel3d-t26-fleet.sh [<first file index>]
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 2
B="✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep"
U="$B/🧪️tests/🔬️unit"
{ echo "$U/🦀️.rs"; echo "$B/🦀️.rs"; sed -n 's/^path = "\.\.\/\.\.\/\(.*\)"$/\1/p' "$U/📦️packages/🦀️rust/Cargo.toml" | while read -r f; do echo "$U/$f"; done; } | tail -n "+${1:-1}" | while read -r file; do
  echo "=== $file"
  python3 "$T/one-fleet-run.py" --minutes=60 --seconds=2700 test-file --json -- "$file" </dev/null
  echo "=== exit $? $file"
done
