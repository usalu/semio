#!/bin/sh
# 🚦 fail-fast chain: preflight (repo loads, gateway initializes) -> gateway build -> flows (abort on dead backend) -> Rust tests -> components -> fast and full flows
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
build @semio-tech/framework-os-mcp-rs:build gwv5
preflight
for f in gaps surface validate validate-old artifact-id hub-folder-refusal no-artifact framework framework-capability; do flow $f 900; done
cd /Users/ueli/Documents/semio
for t in codec_budget_vectors reading_a_missing_artifact a_catalog_only_gateway the_dialog_capability ui_dialog_open every_gateway_input_shape artifact_create_input_refuses an_invalid_artifact_id inference_run_refuses_a_service_the_stored_kind_does_not_declare_like_inference_get inference_run_requires_the_artifact_that_owns_the_kind a_decoded_guest_fault_keeps_its_own_code_and_message_through_the_gateway_mapping; do
  SEMIO_LANGUAGE=en repo test-rust "semio-os-mcp::$t" > "$OLDPWD/$G/gwt3-$t.txt" 2>&1; step "rust-$t exit $? $(grep -aE 'test result|passed|failed' "$OLDPWD/$G/gwt3-$t.txt" | tail -1 | cut -c1-200)"
done
cd "$OLDPWD"
for c in note:note6 gis:gis6 stdio-text:stxt6 stdio:stdio6; do
  set -- $(echo $c | tr ':' ' ')
  build semio-hub-$1-component:component:prototype $2
done
preflight
for f in note-export-stall gis-create-stall validate framework-capability e2e-fast e2e; do flow $f 3600; done
step CHAIN-DONE
