#!/bin/sh
# 🎯️ One queue turn for the pick-target listing: applies targets/apply.py to the build copy, checks both halves, and only
# then applies it to the live tree and runs the view laws. A red check gives the copy back as it was.
# Queue it after the set 1 turn: NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/targets-check.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$PWD/$T/🗑️generated/targets"; mkdir -p "$G"
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
K="$PWD/.cache/native-mcp/targets-backup"; rm -rf "$K"
python3 - "$T" "$K" save <<'PY' || exit 1
import os, shutil, sys
ticket, keep, mode = sys.argv[1:]
m = '🧰️framework/🛍️products/💻️os/🔨️modules/'
files = [m + p for p in ('🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs', '🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs', '🌉️mcp/🧬️schema/🎥️view-tool-schemas/🦀️.rs', '🌉️mcp/🎥️view/🦀️.rs', '🌉️mcp/🎥️view/🐚️live/🦀️.rs', '🌉️mcp/💡️inference/🧰️capability-declarations/🦀️.rs', '🌉️mcp/🎥️view/🧪️tests/🔬️quick/🦀️.rs', '🔌️plugin/🪟️window-kits/🦀️.rs', '🔌️plugin/🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs', '🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs', '🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs', '🔌️plugin/🧵️instance/🖼️render/📦️packages/🦀️rust/Cargo.toml')]
os.makedirs(keep)
for index, path in enumerate(files):
    shutil.copyfile('.cache/native-mcp/src/' + path, f'{keep}/{index}')
open(f'{keep}/files', 'w').write('\n'.join(files))
PY
restore() {
  i=0; while IFS= read -r f || [ -n "$f" ]; do cp "$K/$i" ".cache/native-mcp/src/$f"; i=$((i+1)); done < "$K/files"
  M=".cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎥️view"; rm -rf "$M/🎯️targets" "$M/🧪️tests/🧫️fixtures/targets.json"
  rm -rf ".cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧪️tests/🧭️action-address"
}
python3 "$T/targets/apply.py" copy || { restore; echo "error: apply"; exit 1; }
python3 "$T/action-address/apply.py" || { restore; echo "error: apply address"; exit 1; }
sh "$T/native-cargo.sh" check --offline -p semio-plugin > "$G/check-guest.log" 2>&1 || { restore; echo "error: guest check red, copy restored"; exit 1; }
sh "$T/native-cargo.sh" check --offline -p semio-os-mcp-tools-gateway -p semio-os-mcp-schema --lib --tests > "$G/check-gateway.log" 2>&1 || { restore; echo "error: gateway check red, copy restored"; exit 1; }
echo CHECK-OK
python3 "$T/targets/apply.py" live || exit 1
for f in '🌉️mcp/🎥️view/🎯️targets/🦀️.rs' '🌉️mcp/🎥️view/🧪️tests/🧫️fixtures/targets.json' '🌉️mcp/🧬️schema/🎥️view-tool-schemas/🦀️.rs'; do grep -qxF "$f" "$T/sync-list.txt" || echo "$f" >> "$T/sync-list.txt"; echo "🧰️framework/🛍️products/💻️os/🔨️modules/$f" >> "$T/kept-files.txt"; done
for f in '🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs' '🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs'; do echo "🧰️framework/🛍️products/💻️os/🔨️modules/$f" >> "$T/kept-files.txt"; done
sh "$T/native-cargo.sh" test --offline -p semio-os-mcp-tools-gateway --lib -- view > "$G/view-tests.log" 2>&1
code=$?
sh "$T/native-cargo.sh" test --offline -p semio-plugin-window-kits --lib -- action_address > "$G/address-law.log" 2>&1
echo "address law exit $?"
grep -E "^test result|FAILED|panicked" "$G/address-law.log" | head -10
echo "view tests exit $code"
grep -E "^test result|FAILED|panicked" "$G/view-tests.log" | head -20
