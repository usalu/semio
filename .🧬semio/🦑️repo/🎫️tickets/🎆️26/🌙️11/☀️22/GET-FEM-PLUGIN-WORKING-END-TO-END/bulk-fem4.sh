#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
export BULK_CWD="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
for i in $(seq 1 8); do
  "$D/bulk-law.sh" "$G/g-gumball2.log" -p semio-s-artifact-fem-2d-editor --test editor_app -- gumball:: --nocapture
  if grep -q "^error\[E0\|^error: could not compile" "$G/g-gumball2.log"; then sleep 180; else break; fi
done
