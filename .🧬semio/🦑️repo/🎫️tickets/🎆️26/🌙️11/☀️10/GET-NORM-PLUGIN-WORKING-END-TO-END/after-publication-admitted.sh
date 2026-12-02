#!/bin/bash
# usage: after-publication-admitted.sh <family>...; waits until the publication holds its capacity grant (or ends), then reruns each family suite in turn
T="$(cd "$(dirname "$0")" && pwd)"
admitted(){ local p; p=$(pgrep -f "repo capacity run --memory=2600 --cpu=1 -- repo .*native-exec.ts" | head -1); [ -z "$p" ] && return 0; ! repo capacity status 2>/dev/null | grep "waiting" | grep -q "pid $p\$"; }
sleep 120
until admitted; do sleep 30; done
for f in "$@"; do "$T/nested-rerun.sh" "$f" q5; done
