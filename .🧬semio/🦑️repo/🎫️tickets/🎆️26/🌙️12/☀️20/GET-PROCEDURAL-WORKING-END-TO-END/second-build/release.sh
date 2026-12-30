#!/bin/bash
# 🚀️ Builds, describes and packages the release components on the sealed release capture (release27-sealed.txt) in the 12 GB compiler image: the lanes of earlier captures are parked on the main disk first, procedural opens the new warm lane, and every further group is filed into that lane, parking finished units when less than 4900 MiB are free. Run only when no build of the first capture runs. Usage: release.sh
# @see ../second-build-plan.md
set -u
# Memory of the final links (24 Dec, channel 26): a component link grows the capacity grant unit by unit and is refused after 120 s when the host has no room;
# seen: math 3807 MB (granted, base 1664), draw 3069 to 4100 MB (refused: 2301 MB growth, 411 to 955 MB spare), procedural about 4600 MB (recorded).
# link-wait.sh therefore stops the idle graph service, starts with a 768 MB base grant and ends at a refused component link. Before a link, `repo capacity status`
# must show at least (link size - 768) MB spare; a fleet job that holds the room is waited for, not stopped.
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; generated="$ticket/🗑️generated"
# A cold pass starves on a small base grant (every unit queues for growth: 20 crates in 16 minutes at 768 MB), so the base is 1664 MB here; MEMORY=768 is for a warm link only.
export MEMORY="${MEMORY:-1664}"
kept="$(cat "$here/release27-sealed.txt" 2>/dev/null)"; [ -f "$kept/.snapshot.rows" ] || { echo "release tree not sealed yet: see ../second-build-plan.md" >&2; exit 2; }
! pgrep -f 'describe-group\.sh|describe-all-groups\.sh|start-build\.sh' > /dev/null || { echo "another component build runs" >&2; exit 3; }
[ "$(df -g "$HOME" | awk 'NR>1{print $4}')" -ge 18 ] || { echo "less than 18 GB free: the compiler image may still grow by about 8 GB" >&2; exit 4; }
image="$HOME/.l/3f08/x/p-16c1dec9/m"; lanes="$image/u/l"; id="${kept##*/}"
echo "$kept" > "$generated/snapshot-taken"; : > "$generated/locks-resolved-$id"
if [ ! -e "$generated/release-started-$id" ]; then [ ! -e "$generated/groups-done" ] || mv "$generated/groups-done" "$generated/groups-done.before-$id"; : > "$generated/release-started-$id"; : >> "$generated/groups-done"; fi
# Lanes belong to one capture path, so earlier ones cannot serve this capture; they are parked only when the image cannot hold a cold pass, and come back with park-units.py back.
if [ ! -e "$generated/release-parked-$id" ] && [ "$(df -m "$image" | awk 'NR>1{print $4}')" -lt 6400 ]; then
  for old in "$lanes"/p*; do [ -d "$old" ] && python3 "$ticket/park-units.py" out "$old" "before-release-$id-${old##*/}" crates . ; done
  : > "$generated/release-parked-$id"
fi
before=" $(ls "$lanes" | tr '\n' ' ') "
bash "$ticket/hold-copy.sh" "$kept" & hold=$!; trap 'kill $hold 2>/dev/null' EXIT
if ! grep -qx procedural "$generated/groups-done" 2>/dev/null; then
  bash "$ticket/link-wait.sh" "$generated/release-procedural.log" procedural --facet browser || exit 1
  echo procedural >> "$generated/groups-done"
fi
[ -z "${ONLY:-}" ] || exit 0
lane=""; for folder in $(ls -t "$lanes"); do case "$folder" in p*) lane="$lanes/$folder"; case "$before" in *" $folder "*) ;; *) break ;; esac ;; esac; done
[ -n "$lane" ] || { echo "no warm lane found under $lanes" >&2; exit 5; }
pairs=("flow-extension-draw:semio-s-plugin-flow-draw-component" "flow:semio-hub-flow-component" "flow-extension-brep:semio-s-plugin-flow-brep-component" "flow-extension-math:semio-s-plugin-flow-math-component")
for name in list primitive text logic dictionary bim; do pairs+=("flow-extension-$name:semio-s-plugin-flow-$name-component"); done
pairs+=("playbook:semio-hub-playbook-component" "playbook-module-procedural:semio-s-plugin-playbook-procedural-component")
LANE="$lane" TAG="release" bash "$ticket/describe-all-groups.sh" "${pairs[@]}"
