#!/bin/zsh
# 🤫️ alone-after.sh <stage> <out file of promote-chain.sh>: names the stage in `quiet-pass` when the last would-promote of that chain computes, so its copy is laid meanwhile; keeps its tests back by `hub-slots/quiet` until the chain has ended, then takes that mark away. The mark is only set and removed when it is ours.
s=$1 o=$2; D=$HOME/.local/share/semio; m=$D/hub-slots/quiet; mine="fast-landings, alone-after.sh $$"; trap 'grep -qsF "$mine" $m && rm -f $m' EXIT INT TERM
until [ $(grep -c '^== ' $o) -ge 2 ] && pgrep -f 'bun .*would-promote-capture[.]ts' >/dev/null || grep -q '^EXIT' $o; do sleep 2; done
b=$(date +%s); echo "$s # alone, let go $(date +%T)" >> $D/light-turns/quiet-pass; echo "$(date +%T) let go"
until grep -q '^EXIT' $o; do l=$(grep -l "\"stage\": \"$s\"" $D/light-turns/shared/*.json 2>/dev/null | xargs ls -t 2>/dev/null | head -1); l=${l%.json}.log
 [ ! -e $m ] && [ -f "$l" ] && [ $(stat -f %m $l) -ge $b ] && grep -qa '^\[time\] copy done' $l && { echo "$mine: the test waits for the end of the would-promote" > $m; echo "$(date +%T) copy laid, test held"; }; sleep 2; done; echo "$(date +%T) test goes"
