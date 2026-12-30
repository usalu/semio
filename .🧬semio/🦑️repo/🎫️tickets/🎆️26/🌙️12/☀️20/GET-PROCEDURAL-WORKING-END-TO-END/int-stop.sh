#!/bin/bash
# 🛑️ Ends int-run.sh and every browser and server it started, at once.
cd "$(dirname "$0")" || exit 1
mkdir -p 🗑️generated/int; : > 🗑️generated/int/STOP
kill "$(cat 🗑️generated/int/pid 2>/dev/null)" 2>/dev/null
for pattern in "[i]nt-run.sh" "[m]atrix-run.sh" "[f]allback-cases" "[p]ill-" "[c]ase-one" "[c]hecks.mjs" "[e]xamples.mjs" "[r]eload-stall.mjs" "[i]mport-" "[z]oom-steps" "[t]ools-3d-browser" "[a]cceptance.mjs"; do pkill -9 -f "$pattern"; done
pkill -f "[s]ite-serve.py"
sleep 2
ps -axo pid,command | grep -E "[p]laywright_chromiumdev|[s]ite-serve" | grep -v "zsh -c" | wc -l | tr -d ' '
