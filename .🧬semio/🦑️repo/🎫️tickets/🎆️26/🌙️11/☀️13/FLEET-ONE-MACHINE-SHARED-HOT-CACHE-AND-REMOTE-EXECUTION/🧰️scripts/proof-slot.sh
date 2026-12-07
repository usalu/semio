#!/bin/zsh
export PATH="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/repo-door:$PATH"
# 🎟️ Runs one heavy proof command (tsc, bun test, cargo, repo stage chain) only while it holds one of the host-wide local proof slots, so lanes never starve a land of memory. Local slots in use are capped at max(1, N - 2 * running lands), N default 10, and no new slot starts while system free memory is below $PROOF_MIN_FREE % (default 30) (running lands = START lines without END in the H403 train.log, the rule of H403/slots.sh). Lanes named in $S/priority (one per line) may also take the reserved slot `p`. `repo test-file <paths>` run from the live checkout is first offered to an idle fleet worker (--remote-only, deadline $PROOF_FLEET_DEADLINE s, default 180); any refusal, infrastructure fault or timeout falls back to a local slot, and a fleet failure pauses fleet routing for $PROOF_FLEET_PAUSE s (default 600). The line `proof-slot: <lane> fleet|local ...` says where it ran. Commands over a stage overlay (raw bun/tsc/cargo, repo stage ...) have no fleet carrier and always run locally. usage: proof-slot.sh <lane> <cmd...> | proof-slot.sh --self-test
T=${0:A:h:h}
S=${PROOF_SLOT_DIR:-/Users/ueli/semio-wave-sp/.proof-slots}; N=${PROOF_SLOTS:-10}; LOG=${PROOF_TRAIN_LOG:-$T/🗑️generated/H403/train.log}
LIVE=${PROOF_LIVE_ROOT:-/Users/ueli/Documents/semio}
fleetable() { [ "$1" = repo ] && [ "$2" = test-file ] && [[ "$PWD/" == $LIVE/* ]] && (( ${@[(I)--local]} == 0 && ${@[(I)--remote-only]} == 0 )); }
fleetdown() { [ -f $S/fleet-down ] && (( $(date +%s) - $(stat -f %m $S/fleet-down 2>/dev/null || stat -c %Y $S/fleet-down) < ${PROOF_FLEET_PAUSE:-600} )); }
fleetrun() {
  local lane=$1 out=$(mktemp) pid rc t0=$(date +%s) dl=${PROOF_FLEET_DEADLINE:-180}; shift
  "$@" --remote-only > $out 2>&1 & pid=$!
  while kill -0 $pid 2>/dev/null; do (( $(date +%s) - t0 > dl )) && { kill $pid 2>/dev/null; wait $pid 2>/dev/null; touch $S/fleet-down; echo "proof-slot: $lane fleet deadline ${dl}s, falling back local" >&2; rm -f $out; return 99; }; /bin/sleep 2; done
  wait $pid; rc=$?
  if (( rc == 0 )) || ! /usr/bin/grep -q "no local run\|infrastructure:\|no-idle-machine\|queue-timeout\|unavailable" $out; then cat $out; echo "proof-slot: $lane fleet rc=$rc $(( $(date +%s) - t0 ))s" >&2; rm -f $out; return $rc; fi
  touch $S/fleet-down; echo "proof-slot: $lane fleet refused ($(/usr/bin/grep -m1 -o 'infrastructure: .\{0,60\}\|no local run\|no-idle-machine\|queue-timeout' $out)), falling back local" >&2; rm -f $out; return 99
}
cap() { local r=$(( $(/usr/bin/grep -c START $LOG 2>/dev/null) - $(/usr/bin/grep -c END $LOG 2>/dev/null) )); (( r < 0 )) && r=0; local c=$(( N - 2 * r )); (( c < 1 )) && c=1; print $c; }
memok() { local f=${PROOF_MEMORY_FREE:-$(memory_pressure 2>/dev/null | awk -F': ' '/free percentage/{gsub("%","",$2); print int($2)}')}; (( ${f:-100} >= ${PROOF_MIN_FREE:-30} )); }
used() { local n=0 d o; for d in $S/*(N/); do o=$(awk '{print $2}' $d/owner 2>/dev/null); if [ -n "$o" ] && ! kill -0 $o 2>/dev/null; then rm -rf $d; else n=$((n+1)); fi; done; print $n; }
if [ "$1" = --self-test ]; then
  tmp=$(mktemp -d); trap "rm -rf $tmp" EXIT; fail=0
  chk() { [ "$2" = "$3" ] || { echo "FAIL $1: got $2 want $3"; fail=1; }; }
  LOG=$tmp/log; : > $LOG; chk cap0 $(cap) 10
  echo "00:00:00 START A: x" >> $LOG; chk cap1 $(cap) 8
  echo "00:00:00 START B: x" >> $LOG; chk cap2 $(cap) 6
  echo "00:00:00 START C: x" >> $LOG; chk cap3 $(cap) 4
  echo "00:00:01 END A rc=0" >> $LOG; chk cap4 $(cap) 6
  S=$tmp/s; mkdir -p $S/1 $S/2; echo "x $$ 0" > $S/1/owner; echo "x 999999 0" > $S/2/owner; chk used $(used) 1
  chk run "$(PROOF_SLOT_DIR=$S PROOF_TRAIN_LOG=$LOG PROOF_SLOTS=6 $0 L echo ok 2>&1 | tail -1)" ok
  (cd $tmp && fleetable repo test-file x) && echo "FAIL fleetable-outside" && fail=1
  (cd $LIVE && fleetable repo test-file x) || { echo "FAIL fleetable-live"; fail=1; }
  (cd $LIVE && fleetable repo test-file --local x) && { echo "FAIL fleetable-local"; fail=1; }
  (cd $LIVE && fleetable bun test x) && { echo "FAIL fleetable-bun"; fail=1; }
  mkdir -p $tmp/b; printf '#!/bin/zsh\necho "remote execution required; no local run: infrastructure: 14 x"; exit 1\n' > $tmp/b/repo; chmod +x $tmp/b/repo
  S=$tmp/s2; mkdir -p $S; fleetrun L $tmp/b/repo test-file x >/dev/null 2>&1; chk refuse-rc $? 99; [ -f $S/fleet-down ] || { echo "FAIL pause-not-set"; fail=1; }; fleetdown || { echo "FAIL fleetdown"; fail=1; }
  printf '#!/bin/zsh\necho passed; exit 0\n' > $tmp/b/repo; rm -f $S/fleet-down; fleetrun L $tmp/b/repo test-file x >/dev/null 2>&1; chk ok-rc $? 0
  printf '#!/bin/zsh\necho "1 fail"; exit 1\n' > $tmp/b/repo; fleetrun L $tmp/b/repo test-file x >/dev/null 2>&1; chk verdict-rc $? 1
  printf '#!/bin/zsh\nexec /bin/sleep 30\n' > $tmp/b/repo; PROOF_FLEET_DEADLINE=2 fleetrun L $tmp/b/repo test-file x >/dev/null 2>&1; chk deadline-rc $? 99
  PROOF_MEMORY_FREE=50 memok || { echo "FAIL memok-high"; fail=1; }; PROOF_MEMORY_FREE=10 memok && { echo "FAIL memok-low"; fail=1; }
  (( fail == 0 )) && echo "self-test ok"; exit $fail
fi
lane=$1; shift; mkdir -p $S
if [ -z "$PROOF_NO_FLEET" ] && fleetable "$@" && ! fleetdown; then fleetrun $lane "$@"; rc=$?; (( rc != 99 )) && exit $rc; fi
while true; do
  slots=($(seq 1 $N)); /usr/bin/grep -qx "$lane" $S/priority 2>/dev/null && slots=(p $slots)
  if (( $(used) < $(cap) )) && memok; then
    for i in $slots; do
      d=$S/$i
      if mkdir $d 2>/dev/null; then
        echo "$lane $$ $(date +%H:%M:%S)" > $d/owner
        if (( $(used) > $(cap) )); then rm -rf $d; break; fi
        trap "rm -rf $d" EXIT INT TERM; echo "proof-slot: $lane local slot $i" >&2; nice -n 15 "$@"; exit $?
      fi
    done
  fi
  /bin/sleep 15
done
