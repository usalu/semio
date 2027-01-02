#!/bin/zsh
# 🌆️ Evening of 1 January 2027, by word of the coordinating session (18:40): queues the four test files of `board-in-small-files-stage` as four runs, so that they go one at a time; `fast-landings` opens the gap in `quiet-pass`. When all four have a result: one rehearsal on a copy, then the source folder for the compile on a worker, both through gentle-run.py. Lands and compiles nothing.
O="${0:A:h}"; cd "${O%%/.🧬semio/*}" || exit 9; J="$HOME/.local/share/semio/light-turns/jobs"; F="$O/../../☀️27/FAST-LANDINGS-AND-TESTS"; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; B="$M/🚧️blockers"; N=board-in-small-files-stage
date; python3 -I "$O/board-steps.py" || exit 1
for t in "$B/🧪️tests/🧱️segments/🟦️.test.ts" "$B/🧪️tests/🔬️unit/🟦️.test.ts" "$B/🧪️tests/✂️text/🟦️.test.ts" "$M/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report/🧪️tests/🟦️.test.ts"; do python3 -I "$F/light-keeper.py" add $N "$t" || exit 1; done
L=$((SECONDS+43200)); while :; do
  a=($J/$N-*.json(N)); w=0; for j in $a; do [ -e "${j%.json}.result" ] || [[ "$j" = *.result ]] || w=$((w+1)); done
  [ $#a -ge 4 ] && [ $w -eq 0 ] && break; [ $SECONDS -gt $L ] && { echo "tests without a result after 12 hours: $w"; exit 5; }; sleep 60
done; date; echo "all four tests have a result"
python3 -I "$O/gentle-run.py" 480 /bin/zsh "$O/board-rehearse.sh"; r=$?; echo "REHEARSAL EXIT $r"
python3 -I "$O/gentle-run.py" 240 /bin/sh "$O/carry.sh" board prepare; echo "PREPARE EXIT $?"; date
