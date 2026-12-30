#!/usr/bin/env bash
export SEMIO_REPO_SELF_REINSTALL=off
# Saves the own work of the machines that do not publish and are considered for the one-day trial: g1-m17, then g1-m20; afterwards the rest of worker-unpublished-all.sh. Read-only, one mesh call at a time; stops below 30 GiB free on the hub or at a STOP file in the destination.
set -u
T="$(cd "$(dirname "$0")" && pwd)"; S="$HOME/.local/share/semio"
C=('.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache')
export FLOOR_GIB=30 ORDER=0
run(){ local o=$1 d="$S/${1#g1-}-unpublished-rest-2026-12-27"; mkdir -p "$d"
 for try in 1 2 3; do nice -n 15 python3 -I "$T/worker-unpublished-compare.py" "$o" "" "$d" "${C[@]}" >> "$d/whole.log" 2>&1 && { echo "$(date +%H:%M:%S) $o done"; return 0; }; [ -e "$d/STOP" ] && break; tail -1 "$d/whole.log" | grep -q 'GiB free' && { echo "$(date +%H:%M:%S) $o stopped: less than 30 GiB free"; exit 1; }; sleep 90; done; echo "$(date +%H:%M:%S) $o not finished"; }
while pgrep -f 'mesh-copies[.]py|worker-unpublished-compare[.]py' >/dev/null; do sleep 10; done
export RECENT_MS=1798066800000 SAMPLE=4000; run g1-m17
unset RECENT_MS SAMPLE; REPAIR=1 run g1-m11
nice -n 15 python3 -I "$T/lost-complete.py" g1-m14 "$S/lost-g1-m14-all" >> "$S/lost-g1-m14-all/complete.log" 2>&1; echo "$(date +%H:%M:%S) g1-m14 done: set aside, exit $?"
run g1-m14
export RECENT_MS=1798066800000 SAMPLE=4000; run g1-m20
unset RECENT_MS SAMPLE; run g1-m21
export REPAIR=1; for m in g1-m02 g1-m01 g1-m06 g1-m22 g1-m18; do run $m; done; unset REPAIR
run g1-m07; run g1-m15
