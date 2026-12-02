#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"; R="$D/rebind-run.sh"; G="$D/🗑️generated/rebind"
F2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
rm -f "$G/c3.done"
for n in 1 2 3 4 5 6 7 8; do
  "$R" c3 "$F2" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- a_section_patch_the_diff_guard --nocapture
  grep -aq "could not compile" "$G/c3.log" || break
  sleep 300
done
echo ok > "$G/c3.done"
