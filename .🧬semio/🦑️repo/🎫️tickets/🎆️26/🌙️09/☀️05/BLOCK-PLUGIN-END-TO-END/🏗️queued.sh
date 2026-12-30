#!/usr/bin/env bash
# 🎫️ Runs a script under a capacity grant with top priority: queued.sh <megabytes> <script> <started marker>
cd /Users/ueli/Documents/semio; rm -f "$3"
SEMIO_LANGUAGE=en repo capacity run --memory="$1" --cpu=3 -- "$2" 2>&1 | grep -v '^\[capacity\]\|^Run\|repo\]' &
q=$!
for i in $(seq 1 180); do
 sleep 10; [ -e "$3" ] && break; kill -0 $q 2>/dev/null || break
 for id in $(repo capacity status | grep -E "waiting [^ ]+ command: wants 1 job\(s\), $1 MB" | awk '{print $3}'); do repo scheduler prioritize "$id" --priority=top >/dev/null 2>&1; done
 k=$(repo scheduler status | grep -E "capacity run#[0-9a-f]{64} \[124c177e[^]]*\] $1 MB" | grep -oE 'capacity run#[0-9a-f]{64}' | head -1); [ -n "$k" ] && repo scheduler prioritize "$k" --priority=top >/dev/null 2>&1
 [ $((i % 30)) = 0 ] && echo "waiting $((i*10))s for $1 MB" >&2
done
wait $q
