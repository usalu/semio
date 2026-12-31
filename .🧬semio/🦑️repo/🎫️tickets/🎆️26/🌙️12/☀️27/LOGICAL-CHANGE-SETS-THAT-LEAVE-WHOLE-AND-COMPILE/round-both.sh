#!/bin/zsh
# usage: round-both.sh <log folder> <round> <stage> [what round-tests.sh runs, else rest]; through hub-slot.py. short-round.sh on that stage; when it compiles, in the same slot the long scenarios and the other test programs of the round (round-tests.sh rest), as far as the 45 minutes reach.
T=${0:A:h}; STAGE=$3 zsh $T/short-round.sh $1 $2 || exit $?
R=$2 G=$1; shift 3; exec zsh $T/round-tests.sh $G $R ${@:-rest}
