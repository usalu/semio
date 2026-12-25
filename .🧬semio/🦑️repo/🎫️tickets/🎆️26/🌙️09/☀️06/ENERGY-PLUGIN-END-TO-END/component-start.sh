#!/bin/sh
# usage: component-start.sh SNAPSHOT_ROOT NAME OLD_ROOT LANE — waits until no cargo of ours or BIM's runs, removes our own finished lane of OLD_ROOT (only when its record names that root and nothing uses it; its units stay in the unit cache), then builds the energy component.
here=$(cd "$(dirname "$0")" && pwd); root=${1:?} name=${2:?} old=${3:?} id=${4:?}
lane=/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/$id
# 📌️ Only another component build holds the start; the fleet's own cargo jobs (compile health, remote execution) are not ours or BIM's.
running() { ps -axo pid=,comm=,command= | awk '$2 !~ /(sh|grep|awk)$/' | grep -E "$1" | awk '{print $1}'; }
busy() { [ -n "$(running 'script[.]ts components describe')" ]; }
quiet=0; while [ $quiet -lt 3 ]; do if busy; then quiet=0; else quiet=$((quiet + 1)); fi; sleep 5; done
[ -e "$here/../../../../../../../.cache/energy-goal/no-cargo" ] && { echo "[start] paused by no-cargo"; exit 3; }
if [ -d "$lane" ]; then
  ours=$(printf '%s' "$old" | shasum -a 256 | cut -d' ' -f1)
  grep -q "\"origin\":\"$ours\"" "$lane/lane.json" && grep -q '"crates":\["semio-hub-energy-component"\]' "$lane/lane.json" || { echo "[start] $lane is not the lane of $old, kept"; exit 4; }
  if [ -z "$(lsof +D "$lane" 2>/dev/null)" ] && ! busy; then rm -rf "$lane"; echo "[start] removed $lane"; else echo "[start] $lane is in use, kept"; exit 4; fi
fi
echo "[start] build $(date +%T), image $(df -m /Users/ueli/.l/3f08/x/p-16c1dec9/m | awk 'NR==2{print $4}') MiB free"
# 📌️ The periodic cache collection shrinks the unit store; keep-units.py holds a copy and puts back what it removed, directly before the build.
python3 -I "$here/keep-units.py" restore
# 📌️ GRANT (megabytes) reserves the memory once for the whole build, so that a large crate needs no growth of a small grant.
JOBS=${JOBS:-2} ${GRANT:+repo capacity run --memory="$GRANT" --} sh "$here/component-local.sh" "$root" "$name"
