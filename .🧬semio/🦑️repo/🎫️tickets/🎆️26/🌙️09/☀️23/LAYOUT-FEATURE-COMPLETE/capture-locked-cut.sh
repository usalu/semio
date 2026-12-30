#!/bin/zsh
# 🔒️ Refreshes the three Cargo locks offline, captures the full Layout source and verifies the locks inside the cut.
set -u
cd "$(git rev-parse --show-toplevel)"
export LC_ALL=en_US.UTF-8 SEMIO_LANGUAGE=en
D='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
M=(Cargo.toml 🌎️hub/Cargo.toml '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml')
G="$D/🗑️generated"
externals() { awk '/^\[\[package\]\]/{n=v=s=""} /^name = /{n=$3} /^version = /{v=$3} /^source = /{print n,v,$3}' "$1" | sort; }
for attempt in 1 2 3 4; do
  for m in $M; do
    l="${m%.toml}.lock"; externals "$l" > "$G/lock-before.txt"; cp "$l" "$G/lock-before.lock"
    repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$m" > "$G/lock-metadata.txt" 2>&1 || { echo "refresh failed $m"; grep -aE '^(error|  )' "$G/lock-metadata.txt" | cut -c1-400 | tail -20; cp "$G/lock-before.lock" "$l"; exit 2; }
    externals "$l" > "$G/lock-after.txt"
    echo "$m: $(diff "$G/lock-before.lock" "$l" | grep -c '^[<>]') changed lines, external changes: $(diff "$G/lock-before.txt" "$G/lock-after.txt" | grep -c '^[<>]')"
    diff "$G/lock-before.txt" "$G/lock-after.txt" | head -5
  done
  repo tools exec --light --language=en bun -- "./$D/capture-layout-host.ts" --full --current > "$G/capture.log" 2>&1 || { tail -20 "$G/capture.log" | cut -c1-400; exit 3; }
  root=$(python3 -c "import json;print(json.load(open('$G/layout-current-source.json'))['root'])")
  ok=1
  for m in $M; do
    repo cargo --store=shared --configuration=prototype -- update --workspace --locked --offline --manifest-path "$root/$m" > "$G/lock-probe.txt" 2>&1 || { ok=0; echo "cut lock stale: $m"; grep -a '^error' "$G/lock-probe.txt" | head -3 | cut -c1-300; }
  done
  [ $ok = 1 ] && { echo "CUT OK"; cat "$G/layout-current-source.json"; exit 0; }
done
exit 4
