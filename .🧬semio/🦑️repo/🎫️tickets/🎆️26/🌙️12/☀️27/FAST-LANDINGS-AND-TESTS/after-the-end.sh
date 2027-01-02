#!/bin/zsh
# 🌅️ after-the-end.sh <stage>=<full sum>...: 2 January 2027: started by hand once change-sets has WRITTEN its END (its mark alone goes away between two attempts: 14 seconds at 03:43, and two stages were lifted for half a minute), the quick look for these stages of new files, together, again every three minutes until 7:35. Lifts only what clear-new-files.py finds clean.
T=${0:A:h}; G=$T/🗑️generated; late(){ [[ "$(date +%F%H%M)" > "2027-01-020735" ]]; }
[ -e $HOME/.local/share/semio/light-turns/another-heavy-turn ] && { echo "a trial still runs, nothing lifted"; exit 1; }
look(){ until python3 -I $T/clear-new-files.py "$@" > $G/clear-$$.log 2>&1; do echo "$(date +%T) $1"; grep "STILL HELD" $G/clear-$$.log | cut -c1-260; grep "STILL HELD" $G/clear-$$.log | grep -qvE "silent|no answer|own texts|landing tool would stop" && return 1; late && return 1; sleep 180; done; cut -c1-260 $G/clear-$$.log; }
look "$@"; exit $?
