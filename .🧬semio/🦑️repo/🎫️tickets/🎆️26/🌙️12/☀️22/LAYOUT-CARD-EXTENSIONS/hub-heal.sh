#!/bin/sh
# 🩹️ Builds the Layout component; when the tree moved underneath (lock, manifest or import), catches up and tries again, up to five times: hub-heal.sh release|wasm-prototype
T=$(cd "$(dirname "$0")" && pwd); cd "$T/../../../../../../.." || exit 1; G="$T/🗑️generated"; MODE=${1:-release}; B=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
for n in 1 2 3 4 5; do
  python3 -u -I "$T/fill.py" ✏️s/🔌️plugins 🌎️hub 🧰️framework/🔨️modules 🧰️framework/🛍️products/💻️os ✏️s/🧑‍💻dev > "$G/fill.log" 2>&1
  echo "round $n $(date +%T): $(grep -c '^new' "$G/fill.log") new, $(grep -E '^published' "$G/fill.log")"
  "$B" "$T/source-limits.ts" '🌎️hub/🧩️compositions/📏️layout/🧩️component/📦️packages/🦀️rust/Cargo.toml' 2>/dev/null | python3 -I "$T/raise-limits.py"
  sh "$T/component.sh" "$MODE" && exit 0
  grep -aqE 'cannot update the lock file|cannot be refreshed|not found in|Cannot find module|failed to select a version|was not found in `workspace' "$G/component-$MODE.log" || exit 1
done
