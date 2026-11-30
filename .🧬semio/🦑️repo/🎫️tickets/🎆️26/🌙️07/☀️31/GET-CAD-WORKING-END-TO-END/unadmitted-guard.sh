#!/bin/sh
# 🚨️ Ends every build of this ticket (cargo whose CARGO_TARGET_DIR lies under /Users/ueli/t/cad-*) that was started without admit.sh, and logs it; touches no other process.
# Usage: unadmitted-guard.sh   (runs until killed)
tree() { for c in $(pgrep -P "$1"); do tree "$c"; done; echo "$1"; }
while :; do
  for p in $(pgrep -f 'bin/cargo '); do
    e=$(ps eww -o command= -p "$p" 2>/dev/null | tr ' ' '\n')
    d=$(printf '%s\n' "$e" | sed -n 's/^CARGO_TARGET_DIR=//p' | head -1)
    case $d in /Users/ueli/t/cad-*) printf '%s\n' "$e" | grep -q '^CAD_ADMITTED=' || { echo "$(date +%FT%T) ended unadmitted cargo $p $d" >> /Users/ueli/t/cad-bin/unadmitted.log; kill $(tree "$p") 2>/dev/null; };; esac
  done
  sleep 5
done
