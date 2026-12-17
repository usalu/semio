#!/bin/sh
# ✅️ Runs the en and de Draw browser-acceptance against the 6064 dev serve.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; URL=http://127.0.0.1:6064/
export SEMIO_DEV_STALE_COMPONENT_POLICY=serve PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
for L in en de; do
  repo capacity run --memory=${MEM:-1500} --cpu=1 -- env DRAW_NATIVE_BUILD_MODE=prototype repo tools exec --light bun -- "$T/draw-native-dev.ts" "$G" "accept-$L-dec15" "✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/📜️script.ts" browser-acceptance --serve "$URL" --locale "$L" --output "$G/accept6064-$L" > "$G/accept6064-$L.log" 2>&1
  echo "$L exit $?" >> "$G/accept6064.status"
done
echo done >> "$G/accept6064.status"
