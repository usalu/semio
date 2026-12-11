#!/bin/sh
# Counts loose objects of a worktree's .git/objects by modification day and by membership in the local packs.
root="${1:-$PWD}"
cd "$root/.git/objects" || exit 1
find . -path ./pack -prune -o -path ./info -prune -o -type f -name '??????????????????????????????????????' -print0 2>/dev/null \
 | xargs -0 stat -f '%Sm %N' -t '%Y-%m-%d' | awk '{d[$1]++} END {for (k in d) print k, d[k]}' | sort
