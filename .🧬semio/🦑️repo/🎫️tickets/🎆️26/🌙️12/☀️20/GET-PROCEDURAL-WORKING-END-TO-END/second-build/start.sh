#!/bin/bash
# ▶️ Points the component build at the staged second capture (root.txt) and builds, describes and packages the named components one after another; stops at the first fault. Run only when no build of the first capture runs. Usage: start.sh [<component>...] ; default: procedural flow-extension-draw flow-extension-brep flow-extension-math
# @see ../second-build-plan.md
set -u
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; generated="$ticket/🗑️generated"
kept="$(cat "$here/root.txt")"; [ -f "$kept/.snapshot.rows" ] || { echo "not staged: run stage.sh" >&2; exit 2; }
[ $# -gt 0 ] || set -- procedural flow-extension-draw flow-extension-brep flow-extension-math
echo "$kept" > "$generated/snapshot-taken"; : > "$generated/locks-resolved-${kept##*/}"
[ ! -e "$generated/groups-done" ] || mv "$generated/groups-done" "$generated/groups-done.before-${kept##*/}"
bash "$ticket/hold-copy.sh" "$kept" & hold=$!; trap 'kill $hold 2>/dev/null' EXIT
for component in "$@"; do bash "$ticket/describe-group.sh" "$generated/second-group-$component.log" "$component" || exit 1; done
