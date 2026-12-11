#!/bin/sh
# Prints the loose object count of a worktree every 60 s for $2 minutes, with the per-minute drop, independent of the replica log.
prev=""; i=0
while [ $i -le "$2" ]; do c=$(find "$1/.git/objects" -path "$1/.git/objects/pack" -prune -o -path "$1/.git/objects/info" -prune -o -type f -name '??????????????????????????????????????' -print 2>/dev/null | wc -l | tr -d ' '); echo "$(date +%H:%M:%S) $c ${prev:+drop=$((prev-c))}"; prev=$c; i=$((i+1)); [ $i -le "$2" ] && perl -e 'select(undef,undef,undef,60)'; done
