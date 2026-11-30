#!/bin/bash
# usage: kill-run.sh <family> <tag>  (kills nested-rem.sh run tree and log holders; SIGKILL after 10 s)
T="$(cd "$(dirname "$0")" && pwd)"
tree() { for c in $(pgrep -P "$1"); do tree "$c"; done; echo "$1"; }
ALL=$( { for w in $(pgrep -f "nested-rem.sh .*$1 $2"); do tree "$w"; done; lsof -t "$T/🗑️generated/nested-par/$1/$2.err" 2>/dev/null; } | sort -u)
kill $ALL 2>/dev/null; sleep 10
for p in $ALL; do kill -0 "$p" 2>/dev/null && { kill -9 "$p"; echo "SIGKILL $p"; }; done
echo "killed: $ALL"
