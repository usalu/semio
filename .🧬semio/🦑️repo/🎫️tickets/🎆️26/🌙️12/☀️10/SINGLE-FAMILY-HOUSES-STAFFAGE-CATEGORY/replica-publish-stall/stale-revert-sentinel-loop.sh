#!/bin/sh
d=$(cd "$(dirname "$0")" && pwd)
PL="$HOME/Library/LaunchAgents/tech.semio.fleet.replica.plist"
LOG="$HOME/Library/Logs/semio-fleet-replica.log"
fail(){ echo "$1 FAILED $(date +%H:%M:%S)"; echo "$2" | tail -8; exit 4; }
pass(){ # $1 = since arg for behind sweep ("" = 48h), $2 = scan since
  out=$(python3 -I "$d/stale-revert-sentinel.py" scan "$2" --apply 2>&1) || fail SCAN "$out"
  bs=$(python3 -I "$d/stale-behind-sweep.py" $1 --apply 2>&1) || fail BEHIND-SWEEP "$bs"
  rg=$(python3 -I "$d/stale-regress-sweep.py" $1 --apply 2>&1) || fail REGRESS-CHECK "$rg"
  na=$(python3 -I "$d/never-arrived-sweep.py" --apply 2>&1) || fail NEVER-ARRIVED "$na"
  rb=$(python3 -I "$d/rust-build-sweep.py" --apply 2>&1) || fail RUST-BUILD "$rb"
  echo "$(date +%H:%M:%S) scan: $(echo "$out" | head -1 | cut -c1-110)"
  echo "   behind: $(echo "$bs" | head -1 | cut -c1-160)"
  echo "   regress: $(echo "$rg" | head -1 | cut -c1-110)"
  echo "   $(echo "$na" | tail -1 | cut -c1-200)"
  echo "   $(echo "$rb" | tail -1 | cut -c1-200)"
  restored=$(( $(echo "$out" | tail -n +2 | grep -c " restored$") + $(echo "$bs" | tail -n +2 | grep -c " restored$") + $(echo "$rg" | tail -n +2 | grep -c "restored$") + $(echo "$na" | grep -c " restored g1") + $(echo "$rb" | tail -1 | grep -o "restored=[0-9]*" | cut -d= -f2 | grep . || echo 0) ))
  stf=$( (echo "$out"; echo "$bs"; echo "$na") | tail -n +1 | grep -v "^{" | grep -v "^ *behind:\|scan:" | grep "^🎓️teaching/🏛️architecture/🧍️staffage/" | grep -c " restored$")
  [ "$stf" -gt 0 ] && { echo "STAFFAGE-RESTORED"; (echo "$out"; echo "$bs"; echo "$na") | grep -E " restored( g1.*)?$" | grep "^🎓️teaching/🏛️architecture/🧍️staffage/"; }
  (echo "$out"; echo "$bs") | grep "report-only-staffage" | cut -c1-200 | head -10
  PASS_RESTORED=$restored; PASS_STAFFAGE=$stf
}
while :; do
  s=$(date -v-12M +%H:%M 2>/dev/null || date -d '-12 min' +%H:%M)
  [ "$s" \> "$(date +%H:%M)" ] && s=00:00
  pass "--since=$s" "$s"
  [ "$PASS_STAFFAGE" -gt 0 ] && exit 3
  a=no; grep -q SEMIO_FLEET_BOOT_KILL_MS "$PL" 2>/dev/null || a=yes
  b=no; tail -c 3000000 "$LOG" 2>/dev/null | grep -a '"event"' | grep -aqi lineage && b=yes
  echo "   new-daemon: stopgap-line-gone=$a lineage-event-in-log=$b"
  if [ "$a" = yes ] && [ "$b" = yes ]; then
    pass "" 00:00
    [ "$PASS_RESTORED" -eq 0 ] && { echo "DONE: new daemon running and full pass found nothing"; exit 0; }
  fi
  sleep 240
done
