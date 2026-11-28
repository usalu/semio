#!/bin/zsh
# 🔁️ Runs the world scenario on 9561, retrying while Firefox is killed early (exit 2) or the port is busy (exit 3).
cd "$(dirname $0)"; for i in 1 2 3 4 5; do V=wd PAIRS="world:9561" ./run-actions.sh >/dev/null 2>&1; s=$(cat 🗑️generated/wd-world.status); [ "$s" = 2 -o "$s" = 3 ] || break; sleep 20; done
