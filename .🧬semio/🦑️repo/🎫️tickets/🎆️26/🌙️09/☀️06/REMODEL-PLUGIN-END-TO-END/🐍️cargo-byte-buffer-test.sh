#!/bin/sh
# 🧪️ Queued native tests of the base64 ByteBuffer: the remodeling crate (vectors, content ids, codec and DSL round trips,
# mutation fixtures, SQLite) and its examples. Waits until more than 4 GB are free, then builds under the shared lock.
# Usage (repo root): sh <this file>
export LC_ALL=en_US.UTF-8 SEMIO_UNIT_CACHE_REMOTE=off
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
free() { df -k /System/Volumes/Data 2>/dev/null | awk 'NR==2{print $4}'; }
for package in semio-s-artifact-remodel-remodeling semio-s-artifact-remodel-remodeling-examples; do
  until [ "$(free)" -gt 4194304 ]; do sleep 60; done
  echo "== $package $(date)"
  sh "$ticket/🐍️cargo-direct-test.sh" "$package" ""
  echo "== $package exit $? $(date)"
done
