#!/usr/bin/env bash
# 🏁 Waits (polling every 2 min) until no other run.mjs is alive, then runs the role+io rows (3D, 2D) and the import repro sequence.
cd "$(dirname "$0")/matrix-v3" || exit 2
while [ "$(powershell -NoProfile -Command "(Get-CimInstance Win32_Process -Filter \"Name='node.exe'\" | Where {\$_.CommandLine -match 'run.mjs'} | Measure).Count" | tr -d '\r ')" != "0" ]; do echo "$(date +%H:%M) waiting for another run.mjs"; sleep 120; done
G=../🗑️generated/ov
node run.mjs 3d --only res.error-caption,res.stability,io,role --out $G/40 > $G/40-3d.log 2>&1
node run.mjs 3d --only res.resolve-after-edit,res.error-caption,res.stability,io --out $G/41 > $G/41-3d.log 2>&1
echo finished
