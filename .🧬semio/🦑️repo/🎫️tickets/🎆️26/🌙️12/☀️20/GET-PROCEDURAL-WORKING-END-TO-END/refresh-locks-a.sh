#!/bin/bash
# 🔏️ Refreshes the stale Cargo.lock files after stack A, hub, root, ✏️s, framework and the flow and playbook extensions first. Usage: refresh-locks-a.sh <stale-locks output>
export LC_ALL=en_US.UTF-8
cd "$(dirname "$0")/../../../../../../.." || exit 1
externals() { awk '/^\[\[package\]\]/{n="";v=""} /^name = /{n=$3} /^version = /{v=$3} /^source = /{print n,v}' "$1" | sort; }
refresh() {
  before="$(externals "$1")"
  output="$(SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$PWD/$(dirname "$1")/Cargo.toml" 2>&1 < /dev/null)"; status=$?
  moved="$(diff <(echo "$before") <(externals "$1") | grep -E '^[<>]' | tr '\n' ' ')"
  echo "$(date +%T) exit $status $1 ${moved:+moved: $moved}"
  [ $status = 0 ] || echo "$output" | grep -E '^error' -A6 | head -9
}
first="$(mktemp)"; { echo "🌎️hub/Cargo.lock"; echo "Cargo.lock"; echo "✏️s/Cargo.lock"; echo "🧰️framework/Cargo.lock"; grep -E '^✏️s/🔌️plugins/(🌊️flow|📖️playbook)/🧩️extensions/.*/Cargo.lock$' "$1"; } > "$first"
while read -r lock; do refresh "$lock"; done < "$first"
echo "PHASE1 DONE"
grep 'Cargo.lock$' "$1" | grep -vxF -f "$first" | while read -r lock; do refresh "$lock"; done
echo "ALL DONE"
