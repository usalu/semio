#!/bin/sh
# Runs every test file named in the list given as $1 one by one with the pinned bun from the repository root, $2 files at a time, and writes one result line per file to $3.
list="$1"; jobs="${2:-3}"; out="$3"; : > "$out"
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
run() { f="$1"; out="$2"; bun="$3"; r=$(timeout 590 "$bun" test --timeout 200000 "./$f" 2>&1 | tail -6 | tr '\n' ' '); echo "$f :: $r" >> "$out"; }
export -f run 2>/dev/null
cat "$list" | xargs -P "$jobs" -I{} sh -c 'f="$1"; bun="$2"; out="$3"; r=$(timeout 590 "$bun" test --timeout 200000 "./$f" 2>&1 | tail -6 | tr "\n" " "); echo "$f :: $r" >> "$out"' _ {} "$bun" "$out"
