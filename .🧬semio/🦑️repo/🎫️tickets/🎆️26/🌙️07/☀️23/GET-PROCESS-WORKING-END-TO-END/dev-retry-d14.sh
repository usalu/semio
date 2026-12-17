#!/bin/zsh
# 🔁️ Starts the Process3D dev server on 6022; one attempt per 10 minutes until compile-integration-2026-12-14.md reports green, then immediately and every 2 minutes; stops when the port answers.
export SEMIO_CACHE_PLACEMENT=checkout
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated
cd $R || exit 1
green() { [[ -f $T/compile-integration-2026-12-14.md ]] && grep -qx 'STATUS: GREEN' $T/compile-integration-2026-12-14.md }
for i in {1..60}; do
  curl -sf -o /dev/null http://127.0.0.1:6022/ && exit 0
  SEMIO_LANGUAGE=en SEMIO_VITE_HMR=0 S_OS_PORT=6022 repo capacity run --memory=${DEV_MEMORY:-2560} --cpu=2 -- repo ./📜️script.ts dev playground process3d react prototype > $G/d14-dev.txt 2>&1
  echo "attempt $i rc=$? $(date +%T) green=$(green && echo y || echo n) $(grep -m1 -o 'process\.source\.[a-z-]*' $G/d14-dev.txt)" >> $G/d14-dev-attempts.txt
  if green; then sleep 120; else sleep 600; fi
done
