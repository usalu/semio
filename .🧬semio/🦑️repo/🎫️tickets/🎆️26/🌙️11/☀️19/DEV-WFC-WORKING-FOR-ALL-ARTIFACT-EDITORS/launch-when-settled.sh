#!/bin/sh
# 🛬️ Launches a playground once the shared sources were quiet for 4 minutes and the pixels crate compiles for wasm, then watches it: launch-when-settled.sh <variant> <log>
T=$(dirname "$0"); V=$1; L=$2; end=$(( $(date +%s) + 3600 ))
changed() { find 🧰️framework ✏️s 🌎️hub Cargo.toml -path '*🀄️wfc*' -prune -o -type f \( -name '*.rs' -o -name '*.toml' \) -newermt "$(date -v-4M '+%Y-%m-%d %H:%M:%S')" -print 2>/dev/null | wc -l | tr -d ' '; }
while :; do
  while n=$(changed); [ "$n" != 0 ] && [ "$(date +%s)" -lt $end ]; do echo "$(date +%T) $n changed"; sleep 60; done
  SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown -p semio-framework-pixels > "$L.check" 2>&1 && { echo "pixels compiles $(date +%T)"; break; }
  echo "pixels broken $(date +%T)"; grep -aE -A2 '^error' "$L.check" | cut -c1-220 | head -9
  [ "$(date +%s)" -ge $end ] && { echo GAVE-UP; exit 1; }
  sleep 60
done
python3 "$T/check-framework-fixes.py" || exit 1
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype -- metadata --offline --format-version 1 --manifest-path 🌎️hub/Cargo.toml > "$L.hub.json" 2> "$L.hub.err" || { grep -aE '^error' "$L.hub.err" | cut -c1-240; exit 1; }
python3 "$T/wfc-build-gaps.py" "$L.hub.json" || exit 1
python3 - "$V" "$L" <<'PY'
import os, subprocess, sys
subprocess.Popen(["repo", "dev", "playground", sys.argv[1], "react", "prototype"], stdin=subprocess.DEVNULL, stdout=open(sys.argv[2], "wb"), stderr=subprocess.STDOUT, start_new_session=True, env={**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"})
PY
sleep 15
exec "$T/wait-playground.sh" "$L" "$V"
