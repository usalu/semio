#!/bin/sh
# 🚦 fail-fast chain without the graph-routed gateway build (the dev launcher compiles the gateway): preflight -> flows (abort on dead backend) -> Rust tests -> components -> fast and full flows
G=🗑️generated
step() { echo "$(date +%H:%M) $*"; }
die() { step "ABORT $*"; exit 1; }
preflight() {
  (cd /Users/ueli/Documents/semio && timeout 180 repo capacity status >/dev/null 2>$OLDPWD/$G/c25-pre.txt) || die "repo does not load: $(head -c 200 $G/c25-pre.txt)"
  python3 🐍️init-latency.py $G/c25-init-err.txt 150 | grep -q '"ok": true' || die "gateway initialize failed"
}
flow() {
  python3 🐍️probe-flow.py 🧪️flow-$1.jsonl $2 > $G/c25-$1.txt 2>&1; r=$?; step "flow-$1 exit $r $(tail -1 $G/c25-$1.txt | cut -c1-300)"
  grep -q "backend could not be started" $G/c25-$1.txt && die "backend dead during flow-$1"
  return 0
}
build() {
  rm -f $G/$2-last.txt; sh 🐚️build-retry.sh $1 $2; r=$?; step "$2 build exit $r"
  [ $r -eq 0 ] || die "$1 build failed ($r)"
}
preflight
for f in gaps surface validate validate-old artifact-id hub-folder-refusal no-artifact framework framework-capability; do flow $f 900; done
cd /Users/ueli/Documents/semio
for t in reading_a_missing_artifact_is_not_found_for_every_sub_resource a_catalog_only_gateway_capability_is_refused_by_name_before_any_plugin_is_asked the_dialog_capability_is_refused_by_action_prepare_naming_the_tool_that_runs_it the_dialog_capability_is_the_direct_ui_dialog_open_tool_under_the_dialog_scope ui_dialog_open_builds_exactly_the_open_dialog_shell_command_the_renderer_plans_against ui_dialog_open_refuses_a_missing_or_malformed_argument_before_any_shell_is_asked every_gateway_input_shape_admits_exactly_the_fixture_artifact_ids artifact_create_input_refuses_a_stringified_reply_as_an_artifact_id_before_any_handler an_invalid_artifact_id_is_input_invalid_without_echoing_the_id inference_run_dispatches_a_neutral_declared_service_through_the_infer_command inference_run_dispatches_a_previously_not_wired_service_identically a_decoded_guest_fault_keeps_its_own_code_and_message_through_the_gateway_mapping; do
  SEMIO_LANGUAGE=en repo test-rust "semio-os-mcp::$t" > "$OLDPWD/$G/gwt3-$t.txt" 2>&1; step "rust-$t exit $? $(grep -aE 'test result|passed|failed' "$OLDPWD/$G/gwt3-$t.txt" | tail -1 | cut -c1-200)"
done
cd "$OLDPWD"
preflight
for f in note-export-stall gis-create-stall validate framework-capability e2e-fast e2e; do flow $f 3600; done
step FLOWS-DONE
for c in note:note6 gis:gis6 stdio-text:stxt6 stdio:stdio6; do
  set -- $(echo $c | tr ':' ' ')
  build semio-hub-$1-component:component:prototype $2
done
step CHAIN-DONE
