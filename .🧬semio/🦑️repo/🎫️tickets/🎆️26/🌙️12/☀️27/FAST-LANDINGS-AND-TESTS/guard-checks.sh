#!/bin/zsh
# 🛡️ guard-checks.sh <check-only stage>...: would-promote of the first, then the types of each, one after the other, for the memory guard's stages of 2 January 2027. Started by hand after change-sets' written END and the shell's types; not between 5 and 9, not below 30 GiB, not beside another heavy turn. Ends at the first red, or at 18:00.
T=${0:A:h}; G=$T/🗑️generated
free(){ h=$((10#$(date +%H))); [ ! -e $HOME/.local/share/semio/light-turns/another-heavy-turn ] && { [ $h -lt 5 ] || [ $h -ge 9 ]; } && [ "$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')" -ge 30 ]; }
ready(){ until free && python3 -I $T/hub-calm.py wait 5 > /dev/null && free; do [[ "$(date +%F%H)" > "2027-01-0217" ]] && { echo "$1 NOT CHECKED by 18:00"; exit 1; }; sleep 60; done; }
ready $1; /bin/zsh $T/promote-row.sh $1 || { echo "WOULD-PROMOTE RED"; exit 1; }
for s in "$@"; do
 ready $s; python3 -I $T/stage-sum.py $s
 TYPES7_MEMORY=3072 TYPES7_HEAP=2300 /bin/zsh $T/types-small.sh $s > $G/types7-$s.out 2>&1; echo "$s types exit $? $(date +%T)"; grep -E "VERDICT|^NEW |ENDED|NOT STARTED" $G/types7-$s.out | tail -6 | cut -c1-300
 grep -q "VERDICT no new error" $G/types7-$s.out || exit 1
done
