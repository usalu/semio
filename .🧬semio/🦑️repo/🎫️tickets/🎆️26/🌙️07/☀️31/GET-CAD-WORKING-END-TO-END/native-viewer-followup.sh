#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$here/../../../../../../.."
workspace=$PWD
if [ "${1:-}" != --granted ]; then
  CAD_OVER_PCT=150 CAD_CAP_MB=7680 exec sh "$here/admit.sh" 5120 1 sh "$here/native-viewer-followup.sh" --granted
fi

generated="$here/🗑️generated"
mkdir -p "$generated/native-followup-tmp"
export TMPDIR="$generated/native-followup-tmp"
status=0
hub="$workspace/🌎️hub/🧩️compositions/📐️cad/📦️packages/🦀️rust"
editor="$workspace/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
sync="$workspace/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust"
codec="$workspace/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📦️packages/🦀️rust"
summary="$generated/native-viewer-followup-summary.txt"
: > "$summary"
run() {
  label=$1; directory=$2; shift 2
  result=0
  sh "$here/link-probe.sh" "$label" "$directory" "$@" || result=$?
  echo "$label exit $result" >> "$summary"
  if [ "$result" -ne 0 ]; then status=$result; fi
}
run cad-viewer-archive "$hub" test -p semio-hub-cad --lib cad_viewer_restores_the_edited_editor_archive -- --test-threads=1 --nocapture
export SEMIO_CAD_OPEN_TRACE=1 SEMIO_CAD_PHASE_TRACE=1
run cad-import-phase-trace "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_import_media -- --test-threads=2 --nocapture
unset SEMIO_CAD_OPEN_TRACE SEMIO_CAD_PHASE_TRACE
run cad-history-acceptance "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_history_convergence context:: -- --test-threads=2 --nocapture
run cad-view-model-receipt "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_view_model palette_object_commands_target_the_selected_children -- --test-threads=1 --nocapture
run transaction-inverse-page "$sync" test -p semio-os-store-sync-tests-2 --lib batched_gestures_stream_into_one_open_edit_and_a_closing_gesture_commits_it -- --test-threads=1 --nocapture
run owned-record-text "$codec" test -p semio-os-store-codec-registry --lib original_owned_record_receiving_moves_text_backing_into_the_typed_result -- --test-threads=1 --nocapture
echo done >> "$summary"
exit "$status"
