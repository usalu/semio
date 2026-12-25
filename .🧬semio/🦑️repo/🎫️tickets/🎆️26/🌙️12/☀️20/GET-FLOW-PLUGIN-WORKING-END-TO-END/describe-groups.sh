#!/bin/bash
# 🧺️ Describes the components of the site group by group, each group one compiler pass: describe-groups.sh "<names>" ["<names>" …]; the groups keep what an earlier pass of the same names compiled
T=$(cd "$(dirname "$0")" && pwd -P); LOGS="$T/🗑️generated/site"
for group in "$@"; do
  : > "$LOGS/site-describe.log"
  DESCRIBE="$group" STOP_AFTER=site-describe bash "$T/site/build.sh" site-describe || exit 1
  echo "group done $(date '+%H:%M:%S'): $group"
done
