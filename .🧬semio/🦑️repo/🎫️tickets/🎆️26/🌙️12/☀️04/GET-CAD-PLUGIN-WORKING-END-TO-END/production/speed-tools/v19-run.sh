#!/usr/bin/env bash
# usage: v19-run.sh <v19 port> <work folder> [steps: profile open grow edit]
# The measurements of v19 against v18c (:8803): the named CPU profile of the opening at 165 and 415 objects, opening times
# (3 runs each, alternating), then release-to-object, undo and redo at 165 and 500 objects (3 runs each). One Chrome.
set -u
port=$1; work=$2; shift 2; steps=${*:-profile open grow edit}
tools=$(cd "$(dirname "$0")" && pwd); saved=$HOME/.sbc/saved-sessions
node=$(ls -d "$HOME"/.local/share/semio/node/v24.*/bin/node | head -1)
mkdir -p "$work" && cp "$tools"/*.mjs "$work"/ && cd "$work" || exit 1
load() { sysctl -n vm.loadavg; }
for step in $steps; do case $step in
  profile) for doc in edits150-v6 edits400; do
    echo "== profile $doc, load $(load)"; "$node" open-profile.mjs "$saved/$doc" 127.0.0.1:$port > profile-$doc.txt 2>&1; mv -f open-trace.json trace-$doc.json 2>/dev/null; head -45 profile-$doc.txt; done ;;
  open) for run in 1 2 3; do for doc in edits150-v6 edits400; do for build in 8803 $port; do
    echo "== open $doc on :$build run $run"; "$node" open-phases.mjs "$saved/$doc" 127.0.0.1:$build 1 | tee -a open-$build.txt; done; done; done ;;
  grow) echo "== grow to 500, load $(load)"; MAP=127.0.0.1:8803 MAP_ORIGIN=127.0.0.1:8793 "$node" grow.mjs "$saved/edits400" "$work/profile-500" 500 ;;
  edit) for run in 1 2 3; do for size in 150 500; do for build in 8803 $port; do
    profile=$saved/edits150-v6; [ $size = 500 ] && profile=$work/profile-500
    name=edit-$size-$build-$run; echo "== $name, load $(load)"
    MAP=127.0.0.1:$build MAP_ORIGIN=127.0.0.1:8793 "$node" measure.mjs "$profile" http://127.0.0.1:8793/ 6 "" $name && "$node" report.mjs $name.json | tee $name.txt; done; done; done ;;
esac; done
