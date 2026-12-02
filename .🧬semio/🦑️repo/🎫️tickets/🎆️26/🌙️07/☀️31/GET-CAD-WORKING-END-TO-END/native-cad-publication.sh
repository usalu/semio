#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
generated="$here/🗑️generated"
sync="$root/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust"
export TMPDIR="$generated/native-followup-tmp"
mkdir -p "$TMPDIR"
if [ "${1:-}" = --retry-after ]; then
  browser_pid=$2
  narrow_pid=$3
  narrow_label=${4:-member-local-pair-current}
  narrow_log="$generated/link-$narrow_label.txt"
  until rg -q '^cargo exit [0-9]+$' "$narrow_log" 2>/dev/null; do
    ps -ww -p "$narrow_pid" -o command= | rg -Fq "link-probe.sh $narrow_label" || exit 2
    sleep 10
  done
  rg -q '^cargo exit 0$' "$narrow_log" || exit 1
  while ps -ww -p "$browser_pid" -o command= | rg -q 'browser-followup\.sh.* editing'; do sleep 10; done
  if [ -f "$generated/native-cad-publication-summary.txt" ]; then
    cp "$generated/native-cad-publication-summary.txt" "$generated/native-cad-publication-mid-edit.txt"
  fi
  CAD_OVER_PCT=150 CAD_CAP_MB=7680 exec sh "$here/admit.sh" 5120 1 sh "$here/native-cad-publication.sh" --granted 0 transaction-inverse-page-funded
fi
if [ "${1:-}" = --after-current ]; then
  for pid in "$2" "$3"; do
    while ps -ww -p "$pid" -o command= | rg -q 'stage-all\.sh --(granted|split)|link-probe\.sh transaction-inverse-page-funded'; do
      sleep 10
    done
  done
  inverse=$(sed -n 's/^cargo exit \([0-9][0-9]*\)$/\1/p' "$generated/link-transaction-inverse-page-funded.txt" 2>/dev/null | tail -1)
  if [ -n "${4:-}" ]; then
    digest=$4
    report="$generated/all-journeys-$(printf '%.12s' "$digest")"
    if rg -q '^cad-journey-editing exit [1-9]' "$report/summary.txt"; then
      editing=0
      CAD_FOLLOWUP_VERIFY_SERVED=1 CAD_FOLLOWUP_OUTPUT="$report/isolated-editing" \
        sh "$here/admit.sh" 2560 2 sh "$here/browser-followup.sh" --granted "$digest" editing > "$report/isolated-editing.txt" 2>&1 || editing=$?
      printf 'isolated editing exit %s\n' "$editing" >> "$report/summary.txt"
    fi
  fi
  CAD_OVER_PCT=150 CAD_CAP_MB=7680 exec sh "$here/admit.sh" 5120 1 sh "$here/native-cad-publication.sh" --granted "${inverse:-75}" transaction-inverse-page-funded
fi
if [ "${1:-}" != --granted ]; then
  if [ "$#" -gt 0 ]; then
    while kill -0 "$1" 2>/dev/null; do
      ps -p "$1" -o command= | rg -q 'native-store-regressions\.sh|link-probe\.sh transaction-inverse-page-corrected' || exit 2
      sleep 10
    done
  fi
  inverse=0
  CAD_OVER_PCT=175 CAD_CAP_MB=3136 sh "$here/admit.sh" 1792 1 sh "$here/link-probe.sh" transaction-inverse-page-published "$sync" test -p semio-os-store-sync-tests-2 --test transaction_inverse_page -- --nocapture > "$generated/native-inverse-page-published-admission.log" 2>&1 || inverse=$?
  printf 'transaction-inverse-page-published exit %s\n' "$inverse"
  CAD_OVER_PCT=150 CAD_CAP_MB=7680 exec sh "$here/admit.sh" 5120 1 sh "$here/native-cad-publication.sh" --granted "$inverse"
fi

editor="$root/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
model="$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/🚪️io/📦️packages/🦀️rust"
model_snapshot="$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/🧬️schema/📸️snapshot/📦️packages/🦀️rust"
pdf="$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧪️tests/🔬️pdf-snapshot-value/📦️packages/🦀️rust"
mounted="$root/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/📦️packages/🦀️rust"
hydration="$root/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust"
hydration_replay="$root/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust"
member_open="$root/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/📦️packages/🦀️rust"
summary="$generated/native-cad-publication-summary.txt"
: > "$summary"
status=0
run() {
  label=$1; directory=$2; shift 2
  verdict=0
  sh "$here/link-probe.sh" "$label" "$directory" "$@" || verdict=$?
  if [ "$verdict" -eq 0 ] && ! rg -q '^test result: ok\. [1-9][0-9]* passed;' "$generated/link-$label.log"; then
    printf '%s did not run a matching native test\n' "$label" >&2
    verdict=1
  fi
  echo "$label exit $verdict" >> "$summary"
  if [ "$verdict" -ne 0 ]; then status=$verdict; fi
}
if [ "$#" -gt 1 ]; then
  status=$2
  printf '%s exit %s\n' "${3:-transaction-inverse-page-published}" "$status" >> "$summary"
else
  run transaction-inverse-page-published "$sync" test -p semio-os-store-sync-tests-2 --test transaction_inverse_page -- --nocapture
fi
run mounted-genesis-receipts-current "$mounted" test -p semio-plugin-publication-mounted --lib mounted_group_member_receipts_preserve_noncontiguous_rows_and_exact_all_physical_frames -- --test-threads=1 --nocapture
SEMIO_CAD_OPEN_TRACE=1 run cad-mounted-media-current "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_import_media cad_owned_geometry_media_settles_renders_and_undo_redoes_atomically -- --test-threads=1 --nocapture
run cad-model-genesis-export-current "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_commands_operations original_model_ -- --test-threads=1 --nocapture
run cad-model-genesis-assembly-current "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_commands_operations cad_model_ -- --test-threads=1 --nocapture
run cad-model-genesis-cancel-current "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_commands_operations cancelled_model_genesis_export_returns_its_original_native_cursor_and_pages -- --test-threads=1 --nocapture
run cad-demo-budget-current "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_import_media the_demo_document_loads_within_its_record_budget -- --test-threads=1 --nocapture
run cad-parent-wire-current "$editor" test -p semio-s-artifact-cad-cad-mutations --test cad_mutation_laws installed_parent_operation_wire_uses_the_authored_binary_codec -- --test-threads=1 --nocapture
run cad-history-context-current "$editor" test -p semio-s-artifact-cad-cad-editor --test cad_editor_history_convergence context:: -- --test-threads=1 --nocapture
run model-wire-current "$model" test -p semio-s-artifact-stdio-semio-model-io --lib authored_model_element_forward_and_inverse_are_received_from_their_wire -- --test-threads=1 --nocapture
viewer=0
sh "$here/native-viewer-bounded.sh" --granted || viewer=$?
echo "cad-viewer-bounded exit $viewer" >> "$summary"
if [ "$viewer" -ne 0 ]; then status=$viewer; fi
run model-receiving-comparison-current "$model_snapshot" test -p semio-s-artifact-stdio-semio-model-snapshot --lib --features owned-receiving-measurement complete_model_pack_has_equal_owned_and_native_receiving -- --test-threads=1 --nocapture
run snapshot-genesis-current "$pdf" test -p semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests --lib genuine_pdf_paged_snapshot_export_matches_reference_pack_and_digest -- --test-threads=1 --nocapture
run member-genesis-hydration-current "$hydration" test -p semio-os-store-tests-02 --lib admitted_genesis_hydration_retains_exact_snapshot_and_pack_through_rejection_and_close -- --test-threads=1 --nocapture
run member-genesis-replay-current "$hydration_replay" test -p semio-os-store-tests-06 --lib admitted_genesis_hydration_matches_decoded_empty_store_and_retires_originals -- --test-threads=1 --nocapture
run member-genesis-wire-current "$member_open" test -p semio-os-store-member-open --lib member_genesis_envelope_streams_original_paged_pack_without_flattening -- --test-threads=1 --nocapture
echo done >> "$summary"
exit "$status"
