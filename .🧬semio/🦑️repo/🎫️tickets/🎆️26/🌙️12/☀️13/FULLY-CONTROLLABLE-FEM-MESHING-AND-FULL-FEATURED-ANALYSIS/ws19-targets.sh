#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
ws="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
o="$here/🗑️generated/ws19"
sh "$here/ws19-run.sh" "$ws" "$o/t-session.txt" test -p semio-s-artifact-fem-2d-editor-session --lib --no-fail-fast --message-format short resolve_orchestration
sh "$here/ws19-run.sh" "$ws" "$o/t-live.txt" test -p semio-s-artifact-fem-2d-editor --test editor_live_cleanup --no-fail-fast --message-format short
sh "$here/ws19-run.sh" "$ws" "$o/t-app2.txt" test -p semio-s-artifact-fem-2d-editor --test editor_app_2 --no-fail-fast --message-format short -- mesh_size remove_selection thermal
sh "$here/ws19-run.sh" "$ws" "$o/t-app.txt" test -p semio-s-artifact-fem-2d-editor --test editor_app --no-fail-fast --message-format short -- every_route declared_verbs
echo done > "$o/t-done.txt"
