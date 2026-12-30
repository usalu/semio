#!/bin/sh
# 📦️ Packs an already compiled component number $1 until the optimizer gets through, then publishes the candidate folder.
T="$(cd "$(dirname "$0")/.." && pwd)"; S="$T/🗑️generated/ship"; H="$T/🚢️ship"; mkdir -p "$S"; n="$1"
for t in 1 2 3 4 5 6; do sh "$H/pack.sh" "$n"; grep -q "signal SIG" "$S/site-$n.log" || break; sleep 20; done
grep -q "site exit 0" "$S/site-$n.log" || { echo "packing failed"; exit 1; }
rm -rf "$S/candidate-$n"; cp -Rc "$S/pack/candidate" "$S/candidate-$n"; cp "$S/pack/asset-audit.json" "$S/audit-$n.json"; rm -f "$S/component-$n.wasm"; echo packed
