#!/bin/sh
# gate-run.sh <step …>: one build at a time over the frozen tree; steps are gate:<plugin>, diag:<plugin> or model:<artifact folder>:<package>[,<package>]. Stops below 14 GB free disk.
cd "$(dirname "$0")" || exit 2
B="../../../🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/booked.sh"
for step in "$@"; do
  free=$(df -g /System/Volumes/Data | tail -1 | awk '{print $4}')
  [ "$free" -ge 14 ] || { echo "$step skipped: $free GB free"; continue; }
  kind=${step%%:*}; rest=${step#*:}
  case $kind in
    gate) out="🗑️generated/gate-$rest.txt"; PLUGINS=$rest JOBS=2 sh "$B" 3300 2 sh frozen-test.sh test --test compliance_gate --no-fail-fast -- --test-threads=1 compliance_gate_all > "$out" 2>&1 ;;
    diag) out="🗑️generated/gate-diag-$rest.txt"; PLUGINS=$rest JOBS=2 sh "$B" 3300 2 sh frozen-test.sh test --test compliance_gate --no-fail-fast -- --test-threads=1 diag_examples --nocapture > "$out" 2>&1 ;;
    model) folder=${rest%%:*}; args=""; for p in $(echo "${rest#*:}" | tr , ' '); do args="$args -p $p"; done; out="🗑️generated/gate-model-${folder#*️}.txt"; JOBS=2 sh "$B" 3300 2 sh frozen-artifact-test.sh "$folder" $args --no-fail-fast > "$out" 2>&1 ;;
  esac
  echo "$step exit $? $out"
done
