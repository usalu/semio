#!/bin/zsh
# usage: pt11-gated.sh <log> <cargo args...> ; waits until no wasm build runs, then one cargo
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
log="$1"; shift
until [ "$(pgrep -f 'wasm32-wasip2' | wc -l)" -eq 0 ]; do sleep 20; done
"$T/pt11-run.sh" "$@" > "$log" 2>&1
echo "[gated-done] exit=$?" >> "$log"
