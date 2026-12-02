#!/bin/sh
# 🖍️ Serves the staged Draw build with client HMR off (peer edits cannot reload a journey page), then runs every journey and the attestation pair against it.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; RUN="${1:-h30}"; S="$G/e2e-$RUN.status"
say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
SEMIO_VITE_HMR=0 nohup repo capacity run --memory=1500 --cpu=1 --jobs=1 -- sh "$T/serve-draw-native.sh" > "$G/e2e-$RUN-serve.log" 2>&1 &
sleep 20; URL=""
for i in $(seq 1 120); do
  URL=$(grep -aohE 'http://127\.0\.0\.1:[0-9]+' $(ls -t "$G"/draw-native-serve-*.log | head -1) 2>/dev/null | tail -1)
  [ -n "$URL" ] && [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 3 "$URL/")" = 200 ] && break
  URL=""; sleep 5
done
[ -n "$URL" ] || { say serve failed; exit 1; }
sh "$T/journeys-30.sh" "$RUN" "$URL/"
