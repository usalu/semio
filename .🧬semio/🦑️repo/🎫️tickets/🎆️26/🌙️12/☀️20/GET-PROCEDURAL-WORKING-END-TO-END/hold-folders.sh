#!/bin/bash
# ⏸️ Seals a new capture in which the named folders or files have the version of an earlier complete capture; used while another machine's change is only partly delivered. The live tree is not touched. Usage: hold-folders.sh <capture> <earlier capture> <path relative to the root>... ; prints one JSON line.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"; copy="$1"; good="$2"; shift 2
bun="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; list="$(mktemp)"; trap 'rm -f "$list"' EXIT
for path in "$@"; do for tree in "$copy" "$good"; do (cd "$tree" && [ -e "$path" ] && find "$path" -type f || true); done; done | sort -u > "$list"
files=(); while IFS= read -r file; do cmp -s "$copy/$file" "$good/$file" || files+=("$file"); done < "$list"
echo "${#files[@]} file(s) held" >&2
cd "$good" && exec "$bun" "$ticket/derive-capture.ts" "$copy" "${files[@]}"
