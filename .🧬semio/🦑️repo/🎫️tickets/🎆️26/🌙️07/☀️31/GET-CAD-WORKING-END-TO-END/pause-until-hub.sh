#!/bin/sh
# ⏸️ Pauses this ticket's own cad-test-{hub,io} and session cargo trees and keeps cad-test at lowest priority until the hub wasm cargo exits or 40 minutes pass, then always resumes them.
# Usage: pause-until-hub.sh <hub cargo pid>
hub=$1; stopped=
tree() { echo "$1"; for c in $(pgrep -P "$1"); do tree "$c"; done; }
resume() { for p in $stopped; do kill -CONT "$p" 2>/dev/null; done; }
trap resume EXIT; trap 'exit 1' INT TERM
for c in $(pgrep -f 'bin/cargo '); do
  d=$(ps eww -p "$c" | tr ' ' '\n' | sed -n 's/^CARGO_TARGET_DIR=//p' | head -1)
  case $d in /Users/ueli/t/cad-test-hub|/Users/ueli/t/cad-test-io|/Users/ueli/t/cad-wasm-session) stopped="$stopped $(tree "$c")" ;;
    /Users/ueli/t/cad-test|/Users/ueli/t/cad-test-int) for p in $(tree "$c"); do renice 20 -p "$p" >/dev/null 2>&1; done ;; esac
done
for p in $stopped; do kill -STOP "$p" 2>/dev/null; done
echo "paused:$stopped"
i=0; while kill -0 "$hub" 2>/dev/null && [ $i -lt 240 ]; do sleep 10; i=$((i+1)); done
echo "resumed after $((i*10)) s"
