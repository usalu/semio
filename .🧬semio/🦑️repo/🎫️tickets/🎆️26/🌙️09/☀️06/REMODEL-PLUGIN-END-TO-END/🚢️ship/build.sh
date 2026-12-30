#!/bin/sh
# 🏗️ Builds component number $1 and its offload helper from R, then packs the candidate; the caller holds the native-turn lock.
T="$(cd "$(dirname "$0")/.." && pwd)"; S="$T/🗑️generated/ship"; H="$T/🚢️ship"; mkdir -p "$S"; n="$1"; out="$HOME/.rb/t/native/t/wasm32-wasip2/release/semio_hub_remodel_component"
SEMIO_JOBS=8 sh "$T/🐍️native-component.sh" > "$S/component-$n.log" 2>&1; code=$?; echo "exit $code" >> "$S/component-$n.log"
[ $code = 0 ] || { grep -E '^error' -A9 "$S/component-$n.log" | head -80; exit $code; }
cp -c "$out.wasm" "$S/component-$n.wasm"; cp -c "$out.d" "$S/component-$n.d"
sh "$T/🐍️native-offload.sh" "$HOME/.rb/rc-bdc1" "$S/offload.wasm" > "$S/offload-$n.log" 2>&1 || { echo "offload failed"; tail -5 "$S/offload-$n.log"; exit 1; }
for t in 1 2 3 4; do sh "$H/pack.sh" "$n"; grep -q "signal SIG" "$S/site-$n.log" || break; done; grep -q "site exit 0" "$S/site-$n.log" || exit 1; tail -1 "$S/site-$n.log"
rm -rf "$S/candidate-$n"; cp -Rc "$S/pack/candidate" "$S/candidate-$n"; cp "$S/pack/asset-audit.json" "$S/audit-$n.json"; rm -f "$S/component-$n.wasm"
