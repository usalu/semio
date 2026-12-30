#!/bin/sh
# ⏱️ site-engine.sh <step> [booked MB]: runs one site-build.sh step with two jobs and measures it: minutes, compiled units, peak resident memory of its process tree, MB written below ~/norms-web. Starts only above 18 GB free and ends its own processes below 15.5 GB.
# @see ./site-build.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
step=$1 booked=${2:-2000} tree=${SITE_TREE:-$HOME/norms-web}
out="$here/🗑️generated"; mkdir -p "$out" "$out/no-cores"; : > "$out/no-cores/none.wasm"
log="$out/site-$step.log"; rm -f "$out/site-$step.result" "$out/site-$step.samples"
free() { df -k "$HOME" | awk 'END{printf "%d", $4*1024/1e6}'; }
written() { du -sk "$tree/.cache" "$tree/.out" "$tree"/🧰️framework/*/*/📦️packages/🦀️rust/dist 2>/dev/null | awk '{s+=$1} END{printf "%d", s/1024}'; }
[ "$(free)" -ge 18000 ] || { echo "not started: $(free) MB free, 18000 needed"; exit 3; }
before=$(written) disk=$(free) began=$(date +%s) peak=0 stopped=
SITE_MEMORY=$booked sh "$here/site-build.sh" "$out/no-cores" --force "$step" > "$log" 2>&1 &
root=$!
descendants() { ps -axo pid=,ppid=,rss= | awk -v root="$root" '{p[NR]=$1; q[$1]=$2; r[$1]=$3} END{for(i in p){x=p[i]; while(x>1){if(x==root){print p[i], r[p[i]]; break} x=q[x]}}}'; }
while kill -0 "$root" 2>/dev/null; do
  now=$(descendants | awk '{s+=$2} END{printf "%d", s/1024}'); [ "$now" -le "$peak" ] || peak=$now
  if [ "$(free)" -lt 15500 ]; then stopped=1; for pid in $(descendants | awk '{print $1}'); do kill "$pid" 2>/dev/null || true; done; fi
  echo "[site-engine] $(date +%T) tree ${now} MB, free $(free) MB, rustc $(ps -axo command= | grep -c '[r]ustc .*--crate-name')" >> "$out/site-$step.samples"
  sleep 5
done
status=0; wait "$root" || status=$?
echo "step=$step status=$status${stopped:+ STOPPED-FOR-DISK} minutes=$((($(date +%s) - began + 30) / 60)) seconds=$(($(date +%s) - began)) peakMB=$peak writtenMB=$(($(written) - before)) diskDeltaMB=$((disk - $(free))) compiled=$(grep -cE '^ *Compiling ' "$log" || true)" | tee "$out/site-$step.result"
grep -E "error|refus|Refus|guard|terminat" "$log" | head -15 | cut -c1-400
exit "$status"
