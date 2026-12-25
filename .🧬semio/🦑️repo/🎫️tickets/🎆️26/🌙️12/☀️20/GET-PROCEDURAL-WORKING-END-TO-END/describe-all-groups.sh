#!/bin/bash
# ⛓️ Builds and packages the remaining components one after another in the warm lane; stops at the first fault. Usage: describe-all-groups.sh <component:crate>...
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
image=/Users/ueli/.l/3f08/x/p-16c1dec9/m; lane="$image/u/l/p276d66"; bun="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; done_list="$ticket/🗑️generated/groups-done"; touch "$done_list"
free() { df -m "$image" | awk 'NR>1{print $4}'; }
for pair in "$@"; do
  name="${pair%%:*}"; crate="${pair#*:}"; grep -qx "$name" "$done_list" && continue
  if [ "$(free)" -lt 4900 ]; then
    for earlier in $(tail -r "$done_list"); do
      word="${earlier##*-}"; [ "$earlier" = playbook-module-procedural ] && continue
      python3 "$ticket/park-units.py" out "$lane" "after-$earlier-$$-$name" crates "[-_]$word([-_]|$)"; [ "$(free)" -ge 4900 ] && break
    done
  fi
  "$bun" "$ticket/name-lane.ts" "$lane" "$crate" > /dev/null || exit 1
  echo "BEGIN $name $(date +%T), $(free) MB free"
  bash "$ticket/describe-group.sh" "$ticket/🗑️generated/group-$name.log" "$name" || exit 1
  echo "$name" >> "$done_list"
done
echo "ALL GROUPS DONE $(date +%T)"
