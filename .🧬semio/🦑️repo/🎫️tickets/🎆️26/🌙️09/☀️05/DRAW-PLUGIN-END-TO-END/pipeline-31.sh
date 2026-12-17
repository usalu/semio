#!/bin/sh
# 🔄️ One full Draw verification cycle: granted component build, stage under the serve stale policy, HMR-off serve, every journey; RUN names all outputs.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; RUN="${1:-g31}"; S="$G/e2e-$RUN.status"
say() { echo "[DEBUG] $* $(date +%T)" | tee -a "$S"; }
say start
[ -n "$SKIP_BUILD" ] || { MEM=${MEM:-4200} sh "$T/component-granted-30.sh" "$RUN" || { say build failed; exit 1; }; }
say built
SEMIO_DEV_STALE_COMPONENT_POLICY=serve repo capacity run --memory=1000 --cpu=1 -- sh "$T/draw-stage-26.sh" "$RUN" >> "$G/e2e-$RUN-stage.log" 2>&1 || { say stage failed; exit 1; }
say staged
pkill -f "serve draw react prototype"; sleep 3
SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 nohup repo capacity run --memory=1500 --cpu=1 --jobs=1 -- sh "$T/serve-draw-native.sh" > "$G/e2e-$RUN-serve.log" 2>&1 &
sleep 30; URL=""
for i in $(seq 1 120); do
  URL=$(grep -aohE 'http://127\.0\.0\.1:[0-9]+' $(ls -t "$G"/draw-native-serve-*.log | head -1) 2>/dev/null | tail -1)
  [ -n "$URL" ] && [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 3 "$URL/")" = 200 ] && break
  URL=""; sleep 5
done
[ -n "$URL" ] || { say serve failed; exit 1; }
sh "$T/journeys-30.sh" "$RUN" "$URL/"
