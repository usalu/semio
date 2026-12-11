#!/bin/sh
# 🔄 strictly serial after the 12/11 reboot: gateway build -> gateway flows -> gateway + inference Rust tests -> note/gis/stdio components with probes -> fast and full flows
G=🗑️generated
step() { echo "$(date +%H:%M) $*"; }
rm -f $G/gwv4-last.txt; sh 🐚️build-retry.sh @semio-tech/framework-os-mcp-rs:build gwv4; step "gateway-build exit $? $(tail -1 $G/$(cat $G/gwv4-last.txt).txt)"
for f in gaps surface validate validate-old artifact-id hub-folder-refusal no-artifact framework framework-capability; do
  python3 🐍️probe-flow.py 🧪️flow-$f.jsonl 900 > $G/c20-$f.txt 2>&1; step "flow-$f exit $? $(tail -1 $G/c20-$f.txt)"
done
cd /Users/ueli/Documents/semio
for t in codec_budget_vectors reading_a_missing_artifact a_catalog_only_gateway the_dialog_capability ui_dialog_open every_gateway_input_shape artifact_create_input_refuses an_invalid_artifact_id inference_run_refuses_a_service_the_stored_kind_does_not_declare_like_inference_get inference_run_requires_the_artifact_that_owns_the_kind a_decoded_guest_fault_keeps_its_own_code_and_message_through_the_gateway_mapping; do
  SEMIO_LANGUAGE=en repo test-rust "semio-os-mcp::$t" > "$OLDPWD/$G/gwt2-$t.txt" 2>&1; step "rust-$t exit $? $(grep -aE 'test result|passed|failed' "$OLDPWD/$G/gwt2-$t.txt" | tail -1)"
done
cd "$OLDPWD"
for c in note:note5:note-export-stall gis:gis5:gis-create-stall; do
  set -- $(echo $c | tr ':' ' ')
  rm -f $G/$2-last.txt; sh 🐚️build-retry.sh semio-hub-$1-component:component:prototype $2; step "$1-build exit $?"
  SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c20-$3-err.txt python3 🐍️probe-flow.py 🧪️flow-$3.jsonl 900 > $G/c20-$3.txt 2>&1; step "$3 exit $? $(tail -1 $G/c20-$3.txt)"
done
sh 🐚️build-retry.sh semio-hub-stdio-text-component:component:prototype stxt5; step "stdio-text-build exit $?"
sh 🐚️build-retry.sh semio-hub-stdio-component:component:prototype stdio5; step "stdio-build exit $?"
for f in validate framework-capability e2e-fast e2e; do
  python3 🐍️probe-flow.py 🧪️flow-$f.jsonl 3600 > $G/c21-$f.txt 2>&1; step "post-component flow-$f exit $? $(tail -1 $G/c21-$f.txt)"
done
step CHAIN-DONE
