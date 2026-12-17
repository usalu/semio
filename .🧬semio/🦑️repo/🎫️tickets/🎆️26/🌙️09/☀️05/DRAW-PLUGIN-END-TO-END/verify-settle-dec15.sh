#!/bin/sh
# 🧷️ Serves the staged Draw component with the live shell TS, reruns step 33 under CPU stress, then the layers, tools and acceptance journeys in en and de; RUN names all outputs.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; RUN="${1:-vs}"; S="$G/e2e-$RUN.status"
mkdir -p "$G"; say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
pkill -f serve-draw-native.sh; sleep 2
SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 nohup repo capacity run --operation=interactive-service --memory=800 -- sh "$T/serve-draw-native.sh" > "$G/e2e-$RUN-serve.log" 2>&1 &
sleep 30; URL=""
for i in $(seq 1 120); do
  URL=$(grep -aohE 'http://127\.0\.0\.1:[0-9]+' $(ls -t "$G"/draw-native-serve-*.log | head -1) 2>/dev/null | tail -1)
  [ -n "$URL" ] && [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 3 "$URL/")" = 200 ] && break
  URL=""; sleep 5
done
[ -n "$URL" ] || { say "failed: serve"; exit 1; }
say serving "$URL"
[ -n "$SKIP_STRESS" ] || sh "$T/backspace-undo-stress-dec15.sh" "$URL" 20 4 en "$RUN-stress" | tee -a "$S"
ONLY="layers-en tools-en accept-en layers-de tools-de accept-de" MEM=1500 sh "$T/journeys-30.sh" "$RUN" "$URL/"
pkill -f serve-draw-native.sh
