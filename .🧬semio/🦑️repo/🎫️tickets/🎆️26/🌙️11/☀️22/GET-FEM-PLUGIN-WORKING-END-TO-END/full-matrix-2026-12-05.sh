#!/usr/bin/env bash
# 🧪️ Restarts the four FEM dev servers on the freshly published component, then runs the full v3 browser matrix for 2D, 3D and both viewers.
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; D="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE"
O="$T/🗑️generated/${MATRIX_OUT:-full-1205}"; mkdir -p "$O"; cd "$T/matrix-v3"
[ -n "$MATRIX_RESUME" ] || rm -f "$O"/*.log
up() { for i in $(seq 1 40); do [ "$(curl -s -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:$1/)" = 200 ] && return 0; sleep 3; done; return 1; }
kill_port() { powershell -NoProfile -c "Get-NetTCPConnection -LocalPort $1 -State Listen -ErrorAction SilentlyContinue | % { Stop-Process -Id \$_.OwningProcess -Force }"; }
for p in 6086 6087 6088 6089; do kill_port $p; done; sleep 2
serve() { for k in 1 2 3 4 5 6; do kill_port $2; bash "$D/native-fem-dev.sh" "serve$1"; up $2 && return 0; echo "serve$1 attempt $k failed: $(tail -2 "$D/🗑️generated/nfd-serve$1.log" | tr -s '[:space:]' ' ' | cut -c1-200)"; sleep 20; done; echo "$2 down"; }
serve 2d 6086
serve 3d 6087
bash serve-viewers.sh start both; up 6088; up 6089
for a in ${@:-2d 3d viewer2d viewer3d}; do
  node run.mjs $a --out "$O/$a" ${MATRIX_RESUME:+--resume} >> "$O/$a.log" 2>&1; echo "$a rc=$? pass=$(grep -c '^PASS' "$O/$a.log") fail=$(grep -cE '^(FAIL|BOOT-HANG|ERROR)' "$O/$a.log")"
done
