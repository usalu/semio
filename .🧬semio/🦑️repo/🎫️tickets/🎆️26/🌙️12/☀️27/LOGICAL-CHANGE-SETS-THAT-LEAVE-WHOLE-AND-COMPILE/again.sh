#!/bin/sh
# usage: again.sh <listing|relief|watchers|draw> ; starts one of my routines again after a pause: nice 5 alone for what asks machines, nice 19 alone for what computes (word of the main session, 30 December; every taskpolicy class slows small file work ten times and more); each looks for the mark file ~/.local/share/semio/hub-slots/quiet between two machines or questions and waits while it lies there. To stop one, end it: a stop signal does not hold, the memory guard sends it on. relief: m15, m18, m10, m03, then the slowest. watchers only when the relief is on its second machine and publish times have not risen (word of the main session, 30 December).
C="$(cd "$(dirname "$0")" && pwd)"; G="$C/🗑️generated"; cd "${C%/.🧬semio/*}" || exit 9
run(){ o=$1; n=$2; shift 2; nohup /usr/bin/nice -n "$n" "$@" >> "$G/$o" 2>&1 & echo "$o $!"; }
case "$1" in
listing) run m22-fresh.log 5 sh "$C/m22-fresh.sh";;
relief) run free-watch.out 5 python3 -u -B -I "$C/free-watch.py" 11 m10,m03 --only;;
watchers) run half-watch-3.out 19 python3 -B -I "$C/half-watch-2.py" 39600 1; run names-watch.out 19 python3 -u -B -I "$C/names-watch.py" 11 30; run names-rust.out 19 python3 -u -B -I "$C/names-watch.py" 11 30 --rust;;
draw) echo "ask by draw-scene-check.sh g1-m21 <digest>";;
*) echo "listing, relief, watchers or draw"; exit 2;; esac
