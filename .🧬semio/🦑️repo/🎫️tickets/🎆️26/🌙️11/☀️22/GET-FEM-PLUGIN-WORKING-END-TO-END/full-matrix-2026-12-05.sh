#!/usr/bin/env bash
# 🧪️ Restarts the four FEM dev servers on the freshly published component, then runs the full v3 browser matrix for 2D, 3D and both viewers.
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; D="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE"
O="$T/🗑️generated/${MATRIX_OUT:-full-1205}"; mkdir -p "$O"; cd "$T/matrix-v3"
up() { for i in $(seq 1 100); do [ "$(curl -s -m 5 -o /dev/null -w '%{http_code}' http://127.0.0.1:$1/)" = 200 ] && return 0; sleep 3; done; return 1; }
kill_port() { powershell -NoProfile -c "Get-NetTCPConnection -LocalPort $1 -State Listen -ErrorAction SilentlyContinue | % { Stop-Process -Id \$_.OwningProcess -Force }"; }
for p in 6086 6087 6088 6089; do kill_port $p; done; sleep 2
bash "$D/native-fem-dev.sh" serve2d; up 6086 || echo "6086 down"
bash "$D/native-fem-dev.sh" serve3d; up 6087 || echo "6087 down"
bash serve-viewers.sh start both; up 6088; up 6089
for a in ${@:-2d 3d viewer2d viewer3d}; do
  node run.mjs $a --out "$O/$a" > "$O/$a.log" 2>&1; echo "$a rc=$? pass=$(grep -c '^PASS' "$O/$a.log") fail=$(grep -cE '^(FAIL|BOOT-HANG|ERROR)' "$O/$a.log")"
done
