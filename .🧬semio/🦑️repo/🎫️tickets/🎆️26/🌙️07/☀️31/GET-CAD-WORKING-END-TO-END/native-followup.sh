#!/bin/sh
# 🧪️ Runs the focused hydration law, CAD native suites, and stdio descriptor emitter in one reservation.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$here/../../../../../../.."
workspace=$PWD
if [ "${1:-}" != --granted ]; then
  CAD_OVER_PCT=150 CAD_CAP_MB=7680 exec sh "$here/admit.sh" 5120 1 sh "$here/native-followup.sh" --granted
fi

generated="$here/🗑️generated"
mkdir -p "$generated/native-followup-tmp" "$generated/stdio-describe"
export TMPDIR="$generated/native-followup-tmp"
summary="$generated/native-followup-summary.txt"
: > "$summary"
failures=0
run() {
  label=$1; directory=$2; shift 2
  result=0
  sh "$here/link-probe.sh" "$label" "$directory" "$@" || result=$?
  echo "$label exit $result" >> "$summary"
  if [ "$result" -ne 0 ]; then failures=$((failures + 1)); fi
}

store="$workspace/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust"
editor="$workspace/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
stdio="$workspace/🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/📦️packages/🦀️rust"
run hydration-failure-receipt "$store" test -p semio-os-store-tests-02 --lib hydration_failure_receipt_preserves_both_original_causes_until_funded -- --test-threads=1 --nocapture
export SEMIO_CAD_OPEN_TRACE=1
run cad-native-combined "$editor" test -p semio-s-artifact-cad-cad-editor --no-fail-fast --test cad_editor_import_media --test cad_editor_history_convergence --test cad_editor_view_model -- --test-threads=1 --nocapture
unset SEMIO_CAD_OPEN_TRACE
export SEMIO_DESCRIBE_EMIT_DIR="$generated/stdio-describe"
run stdio-cad-descriptor "$stdio" test -p semio-hub-stdio-cad-component --lib descriptor_is_fresh -- --test-threads=1
echo done >> "$summary"
test "$failures" -eq 0
