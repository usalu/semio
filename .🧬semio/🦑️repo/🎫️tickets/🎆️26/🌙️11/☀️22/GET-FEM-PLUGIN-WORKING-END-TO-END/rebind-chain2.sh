#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"; R="$D/rebind-run.sh"
F3="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; F2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
rm -f "$D/🗑️generated/rebind/chain2.done"
"$R" t3 "$F3" -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- a_section_patch_the_diff_guard --nocapture
"$R" t2 "$F2" -p semio-s-artifact-fem-2d-editor --test editor_app -- a_section_patch_the_diff_guard --nocapture
"$R" fw /c/semio -p semio-os-store-one-item-publication --test commit-policy
echo ok > "$D/🗑️generated/rebind/chain2.done"
