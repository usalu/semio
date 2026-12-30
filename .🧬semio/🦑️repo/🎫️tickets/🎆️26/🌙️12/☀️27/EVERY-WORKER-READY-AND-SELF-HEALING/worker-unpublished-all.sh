#!/usr/bin/env bash
export SEMIO_REPO_SELF_REINSTALL=off
# Second pass by checksum, one machine after another. First the machines of the publish trial (g1-m22, g1-m11, g1-m07, g1-m21, g1-m15: every file of another size or only there), then the rest of g1-m08 and the machines not yet saved, with a sample of the same-size files. g1-m06, g1-m02, g1-m18 and g1-m01 are done. Stop: a STOP file in the destination of the machine.
set -u
T="$(cd "$(dirname "$0")" && pwd)"; S="$HOME/.local/share/semio"; R='🧰️framework/🛍️products/🦑️repo'
run(){ local o=$1 folder=$2 log=$3 d="$S/${1#g1-}-unpublished-rest-2026-12-27" w="$S/lost-all-2026-12-26/$1-unpublished/.work/walk.json"; shift 3; mkdir -p "$d"; [ -f "$w" ] && [ "$o" != g1-m08 ] && export WALK="$w" || unset WALK
 for try in 1 2 3; do nice -n 15 python3 -I "$T/worker-unpublished-compare.py" "$o" "$folder" "$d" "$@" >> "$d/$log" 2>&1 && return 0; [ -e "$d/STOP" ] && return 1; sleep 90; done; return 1; }
C=('.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache')
export ORDER=0
unset SAMPLE
for m in g1-m22 g1-m11 g1-m07 g1-m21 g1-m15; do run $m "" whole.log "${C[@]}"; echo "$(date +%H:%M:%S) $m $?"; done
export ORDER=0 SAMPLE=6000; run g1-m08 "" whole.log "${C[@]}" "$R"; echo "$(date +%H:%M:%S) g1-m08 rest $?"
export SAMPLE=2000
for m in g1-m20 g1-m17 g1-m12 g1-m05; do while pgrep -f 'store-unpublished-save[.]py' >/dev/null; do sleep 30; done; run $m "" whole.log "${C[@]}"; echo "$(date +%H:%M:%S) $m $?"; done
