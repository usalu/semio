#!/bin/sh
# 🧭️ Serves the staged Draw build and runs only the simplify step of the tools-keyboard journey in en and de.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G=$(ls -d "$T"/*generated)
SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 nohup repo capacity run --operation=interactive-service --memory=800 -- sh "$T/serve-draw-native.sh" > "$G/simplify-serve.log" 2>&1 &
sleep 20; URL=""
for i in $(seq 1 120); do
  URL=$(grep -aohE 'http://127\.0\.0\.1:[0-9]+' $(ls -t "$G"/draw-native-serve-*.log | head -1) 2>/dev/null | tail -1)
  [ -n "$URL" ] && [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 3 "$URL/")" = 200 ] && break
  URL=""; sleep 5
done
[ -n "$URL" ] || { echo serve failed; exit 1; }
echo "URL $URL"
for L in en de; do SEMIO_ONLY="simplify" sh "$T/run-tools-30b.sh" $L "$URL/" journey-tools-keyboard-28.mjs simplify-$L.txt; done
echo ALLDONE
