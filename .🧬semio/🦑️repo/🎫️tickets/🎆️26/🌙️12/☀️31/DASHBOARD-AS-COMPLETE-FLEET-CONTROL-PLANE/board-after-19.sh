#!/bin/zsh
# 🌆️ After 19:00 on 1 January 2027, by word of the coordinating session, in turn with fast-landings: puts the tests of `board-in-small-files-stage` into the light line, waits for calm, rehearses on a copy, lays the source folder for the compile on a worker. Prints what it did; lands and compiles nothing.
O="${0:A:h}"; cd "${O%%/.🧬semio/*}" || exit 9; H="$HOME/.local/share/semio"; F="$O/../../☀️27/FAST-LANDINGS-AND-TESTS"; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; B="$M/🚧️blockers"; N=board-in-small-files-stage
while [ "$(date +%Y%m%d%H%M)" -lt 202701011900 ]; do sleep 60; done; date
python3 -I "$O/board-steps.py" || exit 1
python3 -I "$F/light-keeper.py" add $N "$B/🧪️tests/🧱️segments/🟦️.test.ts" "$B/🧪️tests/🔬️unit/🟦️.test.ts" "$B/🧪️tests/✂️text/🟦️.test.ts" "$M/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report/🧪️tests/🟦️.test.ts"
python3 -I "$F/hub-calm.py" wait 240 || { echo "the hub did not get calm in four hours"; exit 1; }
[ "$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')" -ge 28 ] || { echo "below 28 GiB"; exit 4; }
R="$(mktemp -d)"; mkdir -p "$R/.git" "$R/.🧬semio/🦑️repo/🚧️blockers"; cp ".🧬semio/🦑️repo/🚧️blockers/"*.jsonl "$R/.🧬semio/🦑️repo/🚧️blockers/"
echo "copy of the board: $(du -sm "$R" | cut -f1) MB"
# the staged module needs its neighbours by relative path, so a folder of links stands in for the checkout
T="$R/tree"; mkdir -p "$T/$M"; for d in "$PWD/$M"/*; do [ "${d:t}" = "🚧️blockers" ] || ln -s "$d" "$T/$M/${d:t}"; done
ln -s "$PWD/🧰️framework/🔨️modules" "$T/🧰️framework/🔨️modules"; cp -R "$M/🚧️blockers" "$T/$M/"; cp -R "$H/$N/tree/$B/" "$T/$B/"
SEMIO_REPO_SELF_REINSTALL=off nice -n 19 repo "$O/board-rehearsal.ts" "$R" "$PWD/$B" "$T/$B"; echo "REHEARSAL EXIT $?"; rm -rf "$R"
nice -n 19 sh "$O/carry.sh" board prepare; echo "PREPARE EXIT $?"; date
