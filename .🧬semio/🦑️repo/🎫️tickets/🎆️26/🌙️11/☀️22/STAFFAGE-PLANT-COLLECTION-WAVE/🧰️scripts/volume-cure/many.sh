#!/usr/bin/env bash
# Usage: many.sh "<script.ts> [args]"...   several scripts of this folder one after the other with the pinned bun under one capacity request (MEMORY in MB, default 1000); each argument is one command line, split at spaces; CAND in a line stands for 🗑️generated/volume-cure/cand, CATALOG for the vegetation folder of the catalog, OUT for 🗑️generated/volume-cure
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"; ROOT="$(cd "$K/../../../../../../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1000}" -- "$0" "$@"; fi
O="$K/🗑️generated/volume-cure"
for line in "$@"; do
  line="${line//CAND/$O/cand}"; line="${line//CATALOG/$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation}"; line="${line//OUT/$O}"
  read -r -a words <<< "$line"
  echo "== ${words[*]:0:1} ${words[*]:1}" | sed "s|$O|OUT|g; s|$ROOT|ROOT|g"
  timeout "${LIMIT:-1500}" "$BUN" "$HERE/${words[0]}" "${words[@]:1}" 2>&1
done
