#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"; R="$D/rebind-run.sh"; G="$D/🗑️generated/rebind"
F3="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; F2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
rm -f "$G/retry.done"
for n in 1 2 3 4 5 6; do
  "$R" t3 "$F3" -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- a_section_patch_the_diff_guard --nocapture
  grep -aq "could not compile" "$G/t3.log" || break
  sleep 180
done
for n in 1 2 3; do
  "$R" t2 "$F2" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- a_section_patch_the_diff_guard --nocapture
  grep -aq "could not compile" "$G/t2.log" || break
  sleep 180
done
echo ok > "$G/retry.done"
