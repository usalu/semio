#!/bin/bash
# 🧪️ Step 0 compiles the never-compiled crates of one tree, then its laws run, one local Cargo command at a time with one job; a failure does not stop the run. Usage: run-laws.sh [step-id...] (LAWS_TREE, default ~/.l/3f08/release27). Results: 🗑️generated/laws/results.txt (one line per step) and <step-id>.log. A step starts only with LAWS_START_MB (2048) spare in `repo capacity status`, is stopped below LAWS_ABORT_MB (512), and nothing starts while 🗑️generated/laws/stop exists. The fleet takes no part: it carries the live checkout, not a tree outside it.
ticket="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$ticket/../../../../../../.." && pwd)"
tree="${LAWS_TREE:-$HOME/.l/3f08/release27}"
out="$ticket/🗑️generated/laws"
mkdir -p "$out"
manifest() { grep -rlx --include=Cargo.toml "name = \"$1\"" "$tree/✏️s" "$tree/🧰️framework" 2>/dev/null | head -1; }
spare() { (cd "$root" && repo capacity status 2>/dev/null) | head -1 | sed -nE 's/.* (-?[0-9]+) MB spare.*/\1/p'; }
STEPS=(
  "check-value-retirement|check|semio-framework-value-retirement|"
  "check-value-retirement-queue|check|semio-framework-value-retirement-queue|"
  "check-value-retirement-frontier|check|semio-framework-value-retirement-frontier|"
  "check-channel|check|semio-os-channel|"
  "check-store-member-open|check|semio-os-store-member-open|"
  "check-store-document|check|semio-os-store-document|"
  "check-document-media|check|semio-plugin-document-media|"
  "check-docs-envelope|check|semio-plugin-instance-docs-envelope|"
  "check-plugin|check|semio-plugin|"
  "value-retirement|test|semio-framework-value-retirement|"
  "value-retirement-queue|test|semio-framework-value-retirement-queue|"
  "value-retirement-frontier|test|semio-framework-value-retirement-frontier|"
  "channel-original-decode|test|semio-os-channel|original_cursor large_load_parent"
  "store-document|test|semio-os-store-document|"
  "document-media|test|semio-plugin-document-media|"
  "flow-model-node-disable|test|semio-framework-artifact-flow-flow-model|"
  "flow-host-node-disable|test|semio-os-flow|disable"
  "every-example-2d|test|semio-s-artifact-procedural-2d-io|every_example"
  "every-example-3d|test|semio-s-artifact-procedural-3d-io|every_example"
  "latch-2d|test|semio-s-artifact-procedural-2d-preview-eval|a_window_the_link_has_seen"
  "latch-3d|test|semio-s-artifact-procedural-3d-preview-eval|a_window_the_link_has_seen"
  "stale-publication|test|semio-plugin-tests-01|an_overtaken_publication"
  "preview-eval-2d|test|semio-s-artifact-procedural-2d-preview-eval|"
  "preview-eval-3d|test|semio-s-artifact-procedural-3d-preview-eval|"
  "export-bound|test|semio-s-artifact-procedural-2d-svg-publication|an_unproven_export refusals_are_worded"
  "lease-routes|test|semio-plugin-instance-dispatch|host_event_routing"
  "lease-contract|test|semio-plugin-tests-11-2|a_command_arriving_while_a_reply two_replies_in_flight a_retired_queued_reply a_retired_dispatching_reply a_failed_task_resume"
)
record() { echo "$(date +%H:%M) $*" | tee -a "$out/results.txt"; }
for step in "${STEPS[@]}"; do
  IFS='|' read -r id verb package filters <<< "$step"
  if [ "$#" -gt 0 ] && [[ " $* " != *" $id "* ]]; then continue; fi
  path="$(manifest "$package")"
  if [ -z "$path" ]; then record "$id NO-PACKAGE $package"; continue; fi
  while :; do
  while :; do
    if [ -e "$out/stop" ]; then record "$id STOPPED stop-file"; exit 3; fi
    free="$(spare)"
    [ -n "$free" ] && [ "$free" -ge "${LAWS_START_MB:-2048}" ] && break
    sleep 30
  done
  if [ "$verb" = check ]; then arguments=(check --manifest-path "$path" -p "$package" --tests); else arguments=(test --manifest-path "$path" -p "$package" --no-fail-fast -- $filters); fi
  started=$(date +%s)
  (cd "$root" && SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_OFFLOAD=never exec repo cargo --store=shared --configuration=prototype --parallelism=1 -- "${arguments[@]}") > "$out/$id.log" 2>&1 < /dev/null &
  child=$!
  low=""
  while kill -0 "$child" 2>/dev/null; do
    sleep 20
    free="$(spare)"
    if { [ -n "$free" ] && [ "$free" -lt "${LAWS_ABORT_MB:-512}" ]; } || [ -e "$out/stop" ]; then low="spare=${free}MB"; kill -INT "$child" 2>/dev/null; break; fi
  done
  wait "$child"; code=$?
  passed=$(grep -E '^test result:' "$out/$id.log" | sed -E 's/.* ([0-9]+) passed.*/\1/' | awk '{s+=$1} END {print s+0}')
  failed=$(grep -E '^test result:' "$out/$id.log" | sed -E 's/.* ([0-9]+) failed.*/\1/' | awk '{s+=$1} END {print s+0}')
  errors=$(grep -cE '^error(\[E[0-9]+\])?:' "$out/$id.log")
  if [ -n "$low" ] && [ ! -e "$out/stop" ]; then record "$id PAUSED $low, runs again once ${LAWS_START_MB:-2048} MB are spare"; continue; fi
  break
  done
  if [ -n "$low" ]; then verdict="STOPPED $low"
  elif [ "$errors" -gt 0 ] && [ $((passed + failed)) -eq 0 ]; then verdict=BUILD-FAILED
  elif [ "$failed" -gt 0 ]; then verdict=FAILED
  elif [ "$code" -ne 0 ]; then verdict=ERROR
  elif [ "$verb" = check ]; then verdict=PASSED
  elif [ "$passed" -eq 0 ]; then verdict=NO-TESTS
  else verdict=PASSED
  fi
  record "$id $verdict passed=$passed failed=$failed errors=$errors exit=$code seconds=$(($(date +%s) - started))"
  if [ -n "$low" ]; then exit 3; fi
done
