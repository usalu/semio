#!/bin/zsh
# ⛓️ types-chain.sh <stage>...: types-small.sh for each stage, one after the other, urgent ones first; none starts below 23,552 MiB of free disk (exception of the coordinating session, 31 December, 14:10). One verdict line per stage at the end of its own log.
T=${0:A:h}; export TYPES7_MEMORY=${TYPES7_MEMORY:-3072} TYPES7_HEAP=${TYPES7_HEAP:-2300}
for s in "$@"; do
 f=$(df -k /System/Volumes/Data | tail -1 | awk '{print int($4/1024)}'); [ "$f" -ge 23552 ] || { echo "$(date +%T) $s NOT STARTED: $f MiB free"; exit 3; }
 /bin/zsh $T/types-small.sh $s > /dev/null 2>&1; r=$?; l=$T/🗑️generated/types7-${s%-stage}-stage.log; echo "$(date +%T) $s exit $r | $(grep -a '^VERDICT' $l | tail -1 | cut -c1-160)"; grep -aE '^NEW ' $l | cut -c1-260
done
