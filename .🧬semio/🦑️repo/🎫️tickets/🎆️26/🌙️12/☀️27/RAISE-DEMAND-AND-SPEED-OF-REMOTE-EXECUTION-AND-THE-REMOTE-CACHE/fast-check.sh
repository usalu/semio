#!/bin/sh
# 🧪️ Fast type check (by fast-landings, without an overlay) and tests of a check stage in one queue place; exit codes and logs go to a folder below ~/.local/share/semio/rce-logs, never into the ticket.
# Usage, from the checkout root: sh fast-check.sh <stage> <file with test paths> <log folder>
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
stage=$1; list=$2; out=$3
case "$out" in *🎫️tickets*) echo "logs belong below ~/.local/share/semio/rce-logs, not into a ticket folder: it is sent to every machine"; exit 2;; esac
mkdir -p "$out"; : > "$out/result.txt"
say(){ printf '%s %s\n' "$(date +%H:%M:%S)" "$1" >> "$out/result.txt"; }
if grep -qF -f "$(dirname "$0")/banned-tests.txt" "$list"; then say "refused: a banned test is in the list"; exit 7; fi
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/check-banned.py" "$list" >> "$out/result.txt" 2>&1 || { say "refused by check-banned.py"; exit 7; }
quiet=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/🗑️generated/snapshot-running"
hold(){ n=0; [ -e "$quiet" ] && say "held back: the supervised run of fast-landings is going"; while [ -e "$quiet" ]; do n=$((n+1)); [ $n -gt 480 ] && { say "gave up: the supervised run did not end in two hours"; exit 8; }; sleep 15; done; }
hold
if [ "${FAST_CHECK_TYPES:-on}" = off ]; then type=0; say "typecheck left out here: done stage by stage before"; else
say "typecheck started"
node --max-old-space-size=8192 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" "$stage" > "$out/typecheck.log" 2>&1; type=$?; say "typecheck exit $type"
fi
hold
set --; while IFS= read -r file; do [ -n "$file" ] && set -- "$@" "$file"; done < "$list"
say "tests started: $# files"
repo stage test "$stage" --language=en -- "$@" > "$out/tests.log" 2>&1; tests=$?; say "tests exit $tests"
[ "$type" -eq 0 ] && [ "$tests" -eq 0 ]
