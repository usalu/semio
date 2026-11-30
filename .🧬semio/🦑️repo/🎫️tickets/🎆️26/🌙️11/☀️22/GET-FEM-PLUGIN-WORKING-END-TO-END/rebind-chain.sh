#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"; R="$D/rebind-run.sh"
F3="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; F2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
"$R" s3 "$F3" -p semio-s-artifact-fem-3d-editor-session --lib -- a_revision_advanced a_completed_job
"$R" h3 "$F3" -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- a_display_only_edit_settles
"$R" n3 "$F3" -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- a_node_patch_the_diff_guard
"$R" h2 "$F2" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- a_display_only_edit_settles
"$R" n2 "$F2" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- a_node_patch_the_diff_guard
"$R" fw /c/semio -p semio-os-store-one-item-publication --test commit-policy
echo ok > "$D/🗑️generated/rebind/chain.done"
