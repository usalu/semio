#!/bin/zsh
# 🎖️ promote-critical.sh <light turn to let go first> <stage>...: would-promote for the critical path; waits until that turn has laid its copy, because a would-promote always comes first at the copy lock.
T=${0:A:h}; l=$HOME/.local/share/semio/light-turns/shared/$1.log; shift; n=0
until grep -aq '^\[time\] copy done' $l || [ $n -gt 150 ]; do sleep 4; n=$((n+1)); done
exec /bin/zsh $T/promote-together.sh "$@"
