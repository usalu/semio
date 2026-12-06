#!/bin/zsh
# 🔁 Runs the v11 browser gates (grouped Firefox, mounted Viewer, Chromium, cold laws) against the resumed publication.
T=${0:A:h}
G="$T/🗑️generated"
C=full-d1204-wasi-viewer-v11
R=${R:-v11r}
GROUP="${GROUP:-$C-browser}" COLD="${COLD:-full-d1204-cold-viewer-$R}" VIEWER="${VIEWER:-full-d1204-viewer-$R}" CHROMIUM="${CHROMIUM:-full-d1204-chromium-$R}" NATIVE="${NATIVE:-full-d1204-viewer-archives-v11r}"
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="${SEMIO_SCHEDULER_DIRECTORY:-$G/browser-publish-scheduler}"
cd "$T" || exit 1
[[ $(<"$G/$C.status") == 'published status=0' ]] || exit 1
export PROCESS_ACCEPTANCE_ISOLATED_TARGET=1 PROCESS_ACCEPTANCE_ALL_COMPONENTS=1
export V="$GROUP" PROCESS_ACCEPTANCE_IDENTITY_TAG=$C PROCESS_ACCEPTANCE_SOURCE_TAG=$C PROCESS_ACCEPTANCE_SOURCE_CONSUMERS_REQUIRED=1
export EXPECTED_PROCESS_IDENTITY=$(<"$G/$C-process-identity.value") EXPECTED_ROBOTIC_IDENTITY=$(<"$G/$C-robotic-identity.value")
preview=$(pgrep -f '^/bin/zsh ./serve-6022.sh' | head -1)
[[ -z $preview ]] || export BROWSER_PREVIEW_PID=$preview
print -r -- "[\"$COLD\", \"$VIEWER\", \"$CHROMIUM\"]" > "$G/$C-source-consumers.json"
zsh ./run-grouped-browser-acceptance.sh > "$G/v11r-grouped.log" 2>&1 &
group_pid=$!
if [[ ${ONLY_GROUP:-0} == 1 ]]; then wait; exit; fi
until [[ -s "$G/$NATIVE/status" ]]; do sleep 10; done
python3 run-process-candidate-cold.py --candidate $C --source-tag $C --tag $COLD > "$G/$COLD-dispatch.log" 2>&1 &
until [[ -s "$G/$GROUP-group.status" ]]; do kill -0 $group_pid 2>/dev/null || break; sleep 10; done
python3 run-viewer-copy-controller.py $C $NATIVE $VIEWER --after-group $GROUP --group-phase > "$G/$VIEWER-dispatch.log" 2>&1 &
python3 run-chromium-acceptance.py $C $VIEWER $C $CHROMIUM --group $GROUP --group-phase > "$G/$CHROMIUM-dispatch.log" 2>&1 &
wait
