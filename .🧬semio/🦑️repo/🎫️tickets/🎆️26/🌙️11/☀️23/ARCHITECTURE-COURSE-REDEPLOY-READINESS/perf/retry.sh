#!/bin/sh
# 🔁️ Runs a probe again while its browser was closed from outside (other agents share the machine). Usage: sh retry.sh node probe.mjs args…
for attempt in 1 2 3 4 5; do
  "$@" > /tmp/perf-retry.$$ 2>&1 && { grep -v "^\[pid\|launching\|launched" /tmp/perf-retry.$$; rm -f /tmp/perf-retry.$$; exit 0; }
  grep -q "has been closed\|unsettled top-level" /tmp/perf-retry.$$ || { grep -v "^\[pid\|launching\|launched" /tmp/perf-retry.$$; rm -f /tmp/perf-retry.$$; exit 1; }
done
echo "gave up after 5 browser losses"; rm -f /tmp/perf-retry.$$; exit 1
