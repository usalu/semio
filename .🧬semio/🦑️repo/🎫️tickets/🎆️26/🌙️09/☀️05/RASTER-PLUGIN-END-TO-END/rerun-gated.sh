#!/usr/bin/env bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
G="$T/🗑️generated"
while [ ! -f "$G/suites-done.txt" ] && pgrep -f rerun-suites.sh >/dev/null; do sleep 15; done
rm -f "$G/suites-done.txt"
while [ "$(stat -f %m ~/.local/bin/repo)" -le 1796801628 ]; do sleep 60; done
echo "repo installed $(date +%H:%M)"
until grep -qE "\[stroke-latency\]|test result|exit=" "$G/stroke/run9.txt" 2>/dev/null; do sleep 30; done
echo "run9 ended $(date +%H:%M)"
exec "$T/rerun-suites.sh"
