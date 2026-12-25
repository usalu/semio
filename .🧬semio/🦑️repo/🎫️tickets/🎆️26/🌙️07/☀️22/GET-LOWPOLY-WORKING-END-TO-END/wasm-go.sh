#!/bin/zsh
# 🦀️ Builds the browser component as <name>, keeps the test runs on hold and prints the errors. Usage: wasm-go.sh <name starting with wasm>
here=${0:A:h}; out="$here/🗑️generated"; hold=$HOME/.lp/data/hold.pid
zsh "$here/build-component.sh" "$1" >/dev/null 2>&1 & build=$!

kill -0 $(cat "$hold") 2>/dev/null || { nohup sleep 40000 >/dev/null 2>&1 & echo $! > "$hold"; echo hold > "$out/queue/1-0000000000-$(cat "$hold")"; }
wait $build; tail -1 "$out/lane.txt"; grep -A12 '^error' "$out/$1.log" | cut -c1-240 | head -60
