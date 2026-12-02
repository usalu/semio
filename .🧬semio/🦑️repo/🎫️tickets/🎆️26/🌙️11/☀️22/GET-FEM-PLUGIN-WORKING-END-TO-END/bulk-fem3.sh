#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
until grep -q "^EXIT" "$G/f-select.log" 2>/dev/null; do sleep 20; done
export BULK_CWD="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
"$D/bulk-law.sh" "$G/g-gumball.log" -p semio-s-artifact-fem-2d-editor --test editor_app -- gumball:: --nocapture
