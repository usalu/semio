#!/bin/sh
# 🧪️ Type check and tests of the combined check stage in one queue place; exit codes and logs go to 🗑️generated.
# A file first.sh in the log folder runs before the check, once.
# Usage, from the checkout root: sh combined-check.sh <stage> <file with test paths> <log folder>
export SEMIO_REPO_SELF_REINSTALL=off
stage=$1; list=$2; out=$3; mkdir -p "$out"; : > "$out/result.txt"
say(){ printf '%s %s\n' "$(date +%H:%M:%S)" "$1" >> "$out/result.txt"; }
[ -f "$out/first.sh" ] && mv "$out/first.sh" "$out/first.started.sh" && sh "$out/first.started.sh"
say "typecheck started"
repo stage typecheck "$stage" --language=en > "$out/typecheck.log" 2>&1; type=$?; say "typecheck exit $type"
set --; while IFS= read -r file; do [ -n "$file" ] && set -- "$@" "$file"; done < "$list"
say "tests started: $# files"
repo stage test "$stage" --language=en -- "$@" > "$out/tests.log" 2>&1; tests=$?; say "tests exit $tests"
[ "$type" -eq 0 ] && [ "$tests" -eq 0 ]
