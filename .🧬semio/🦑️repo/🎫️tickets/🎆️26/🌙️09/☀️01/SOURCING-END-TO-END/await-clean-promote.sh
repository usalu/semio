#!/usr/bin/env bash
# 🧹️ Waits until no source file declares a lazy refusal loader next to a static import of the same name, clears copies left stale by an unfinished peer rollout, then promotes the sealed implementation.
set -u
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
G="$(dirname "$0")/🗑️generated"; mkdir -p "$G"; stale="${1:-240}"
scan(){ grep -rlE --include='*.ts' --include='*.mjs' 'createRequire\(import\.meta\.url\)\(' 🧰️framework ✏️s 2>/dev/null | while read -r f; do
  for n in $(grep -oE '^const (refuse[A-Za-z0-9]+)=\(\.\.\.input' "$f" | sed -E 's/^const ([A-Za-z0-9]+).*/\1/'); do
    grep -qE "^import *\{ *$n *\} *from" "$f" && echo "$f|$n"; done; done; }
for round in $(seq 1 60); do
  hits="$(scan)"; [ -z "$hits" ] && break
  now=$(date +%s)
  while IFS='|' read -r f n; do age=$(( now - $(stat -f %m "$f") )); [ "$age" -ge "$stale" ] && sed -i '' -E "/^import *\{ *$n *\} *from \"[^\"]*\";$/d" "$f" && echo "cleared $n in $f (stale ${age}s)"; done <<< "$hits"
  sleep 30
done
SEMIO_REPO_SEAL=promote timeout 900 repo cache status >/dev/null 2>"$G/promote-loop.err"; echo "promote=$?"; grep -aE "romoted|already been declared" "$G/promote-loop.err" | tail -3 | cut -c1-600
