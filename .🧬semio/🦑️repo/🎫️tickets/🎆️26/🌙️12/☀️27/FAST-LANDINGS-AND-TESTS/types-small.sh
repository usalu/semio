#!/bin/zsh
# 🐁️ types-small.sh <stage>: the types of a small, urgent stage on a copy of its own (turn-7), beside the lane; its memory is booked at the gate like every other. One at a time (lock types7-small.lock). Word of the coordinating session, 31 December, 05:14, for repairs of live.
[ -n "$SMALL_ALONE" ] || { export SMALL_ALONE=1; exec /usr/bin/lockf -k $HOME/.local/share/semio/hub-slots/types7-small.lock /bin/zsh $0 "$@"; }
python3 -I ${0:A:h}/hub-calm.py wait 600 || { echo "NOT STARTED: the hub is too busy"; exit 6; }
export TYPES7_ALONE=1 TYPES7_COPY=turn-7 TYPES7_MEMORY=${TYPES7_MEMORY:-1536} TYPES7_HEAP=${TYPES7_HEAP:-1100}  # 🧠️ four files peaked at 696 MB; the guard ends a check that needs more, then name it larger
exec /bin/zsh ${0:A:h}/types-row.sh $1
