#!/bin/sh
# 🦀️ Runs the semio-os-mcp gateway Rust tests one by one in the default sealed mode; $1 names the output prefix.
cd "$(dirname "$0")/../../../../../../.." || exit 1
G="$(cd "$(dirname "$0")" 2>/dev/null; pwd)"; G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
for t in reading_a_missing_artifact_is_not_found_for_every_sub_resource a_catalog_only_gateway_capability_is_refused_by_name_before_any_plugin_is_asked the_dialog_capability_is_refused_by_action_prepare_naming_the_tool_that_runs_it the_dialog_capability_is_the_direct_ui_dialog_open_tool_under_the_dialog_scope ui_dialog_open_builds_exactly_the_open_dialog_shell_command_the_renderer_plans_against ui_dialog_open_refuses_a_missing_or_malformed_argument_before_any_shell_is_asked every_gateway_input_shape_admits_exactly_the_fixture_artifact_ids artifact_create_input_refuses_a_stringified_reply_as_an_artifact_id_before_any_handler an_invalid_artifact_id_is_input_invalid_without_echoing_the_id inference_run_dispatches_a_neutral_declared_service_through_the_infer_command inference_run_dispatches_a_previously_not_wired_service_identically a_decoded_guest_fault_keeps_its_own_code_and_message_through_the_gateway_mapping; do
  o="$G/$1-$(printf %s "$t" | cut -c1-40).txt"
  env -u SEMIO_REPO_SEAL SEMIO_LANGUAGE=en repo test-rust "semio-os-mcp::$t" > "$o" 2>&1
  echo "$t exit $? $(grep -aE 'test result' "$o" | tail -1 | cut -c1-120)"
done
