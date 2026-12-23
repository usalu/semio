#!/bin/sh
# 🔎️ Asks the shared Rust loop for a check of the whole Forms workspace that starts after this moment and prints its result: rust-check.sh [<path or crate text to filter errors by>]. It never starts Cargo. Run it in the background; many callers share one round. A leading `local|test|fleet <log-name>` is ignored, crate names after it filter. Full log: 🗑️generated/rust/round-<n>.log
here=$(cd "$(dirname "$0")" && pwd); box="$here/🗑️generated/rust"; mkdir -p "$box/requests"
case "$1" in local|test|fleet) shift; [ $# -gt 0 ] && shift ;; esac
id="$(date +%s)-$$"; : > "$box/requests/$id"
until [ -f "$box/answer-$id" ]; do sleep 5; done
round=$(cat "$box/answer-$id"); rm -f "$box/answer-$id"; log="$box/round-$round.log"
echo "ROUND $round $(grep -E '^EXIT' "$log" | tail -1)"; cat "$box/round-$round.txt"
for text in "$@"; do echo "== $text"; grep -E -A12 '^error' "$log" | grep -F -B3 -A9 -- "$text" | head -120; done
grep -q '^EXIT 0' "$log"
