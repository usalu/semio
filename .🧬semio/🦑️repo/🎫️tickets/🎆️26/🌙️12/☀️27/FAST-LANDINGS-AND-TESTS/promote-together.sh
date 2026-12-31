#!/bin/zsh
# 🎟️ promote-together.sh <stage name>...: one would-promote call for all of them, in the order they land, at the same lock as promote-row.sh. Sums before and after; PROMOTE_NICE=0 for every run whose stages land on 31 December, always one at a time (coordinating session, 14:57); else 19. exit 0 counts for all when they land in this order with no other landing of a promoted tool in between. Exit 1: the rows name the file, then only its stage runs alone.
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
T=${0:A:h}; G=$T/🗑️generated; cd /Users/ueli/Documents/semio || exit 9; l=$G/promote-together-$(date +%H%M%S).log
sums() { python3 -I $T/stage-sum.py $@ | awk '{print substr($1,1,16),$3}'; }
/usr/bin/lockf -k $HOME/.local/share/semio/hub-slots/would-promote.lock /bin/zsh -c 'l=$1; t=$2; shift 2; python3 -I "$t/stage-sum.py" "$@" > "$l.sums"; exec nice -n ${PROMOTE_NICE:-19} python3 -I "$t/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/would-promote.py" "$@"' - $l $T $@ > $l 2>&1; r=$?
[ -s $l.sums ] || { echo "NEVER STARTED: ended with $r while it waited at the lock | $(date +%T)"; exit 3; }
a=$(awk '{print substr($1,1,16),$3}' $l.sums); echo "$a"; [ "$a" = "$(sums $@)" ] || { echo "A STAGE CHANGED MEANWHILE, the run does not count"; r=2; }
tail -5 $l | cut -c1-300; echo "exit $r | $(date +%T) | $l:t"; exit $r
