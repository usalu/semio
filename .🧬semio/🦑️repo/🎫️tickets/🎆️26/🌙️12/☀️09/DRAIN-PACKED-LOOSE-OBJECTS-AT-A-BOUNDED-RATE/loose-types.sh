#!/bin/sh
# Types of the loose objects of a worktree written in the last N minutes (default one day), as git sees them.
root="${1:-$PWD}"; minutes="${2:-1440}"
cd "$root/.git/objects" || exit 1
find . -path ./pack -prune -o -path ./info -prune -o -type f -mmin "-$minutes" -name '??????????????????????????????????????' -print 2>/dev/null \
 | sed 's#^\./\(..\)/#\1#' | git -C "$root" -c core.fsmonitor=false cat-file --batch-check='%(objecttype)' | sort | uniq -c
