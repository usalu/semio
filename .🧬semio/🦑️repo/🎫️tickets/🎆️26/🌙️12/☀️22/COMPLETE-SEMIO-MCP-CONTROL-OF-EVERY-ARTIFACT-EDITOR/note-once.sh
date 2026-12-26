#!/bin/sh
# 🗒️ One note relink for a guest-only change, inside the held turn: proves the describe emitter does not depend on the changed crates
# (then records it as current, else native-models.mjs rebuilds it), checks the touched lib, builds and packs note. Each step gates the next.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration"; B="$HOME/.local/share/semio/launcher/bin/bun"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" tree --offline --locked -e normal,build --prefix none --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml" >"$O/emitter-tree.log" 2>&1 || { echo "error: cargo tree failed"; exit 1; }
rows="$(grep -c '^semio-' "$O/emitter-tree.log")"
hits="$(grep -E '^(semio-plugin-actor-input|semio-plugin-actor-input-decoder|semio-plugin-reactor-context|semio-framework-actor-retained-context|semio-hub-process-editor-app) ' "$O/emitter-tree.log" | awk '{print $1}' | sort -u | tr '\n' ' ')"
echo "emitter tree: $rows semio rows, changed crates in it: ${hits:-none}"
[ "$rows" -gt 0 ] || { echo "error: empty tree"; exit 1; }
if [ -z "$hits" ]; then python3 "$T/note-emitter-keep.py" || exit 1; fi
NATIVE_FIRST=1 sh "$T/native-cargo.sh" check --offline --message-format=short -p semio-plugin-reactor-context >"$O/note-check.log" 2>&1 || { echo "error: reactor context check is red"; grep -E "error" "$O/note-check.log" | head; exit 1; }
echo "reactor context check green"
sh "$T/native-cargo.sh" --hold "$B" "$T/native-models.mjs" local note
