#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
while ! grep -q "prototype-live-build exit=" "$ticket/integration-verdicts.txt" 2>/dev/null; do
  pgrep -f build-prototype-cohort-live >/dev/null || { grep -q "prototype-live-build exit=" "$ticket/integration-verdicts.txt" 2>/dev/null || echo "prototype-live-build exit=lost at $(date +%T)" >> "$ticket/integration-verdicts.txt"; }
  sleep 15
done
if grep -q "prototype-live-build exit=0" "$ticket/integration-verdicts.txt"; then exec "$ticket/run-integration-suite.sh"; fi
