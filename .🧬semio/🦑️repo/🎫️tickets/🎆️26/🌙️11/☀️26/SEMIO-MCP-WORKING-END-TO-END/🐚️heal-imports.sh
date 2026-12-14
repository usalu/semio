#!/bin/sh
# 🩹️ Imports each given module until it loads; every "Export named X not found in module M" is healed by a three-way merge of M from whichever of HEAD~1/HEAD defines X (live edits kept); stops on a conflict or anything else.
B="$(cd "$(dirname "$0")" && pwd)/🗑️generated/flight67-backup"; S="${TMPDIR:-/tmp}"; mkdir -p "$B"; BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); R=$(pwd)
for m in "$@"; do n=0
 while [ $n -lt 40 ]; do n=$((n+1))
  e=$(timeout 120 "$BUN" -e "await import('./$m')" 2>&1 | grep -m1 -E "Export named|export '|Cannot find module")
  [ -z "$e" ] && { echo "OK $m"; break; }
  x=$(printf %s "$e" | sed -E "s/.*xport (named )?'([^']+)'.*/\2/"); f=$(printf %s "$e" | sed -E "s/.*in module '([^']+)'.*/\1/; s|^$R/||")
  case "$f" in .*) f=$(printf %s "$e" | sed -E "s/.*in '([^']+)'.*/\1/"); f="$(dirname "$m")/$f";; esac
  [ -f "$f" ] || { echo "STOP $e"; break; }
  if git show "HEAD~1:$f" 2>/dev/null | grep -q "$x"; then b=HEAD; t=HEAD~1; elif git show "HEAD:$f" 2>/dev/null | grep -q "$x"; then b=HEAD~1; t=HEAD; else echo "MISSING $x in $f"; break; fi
  cp "$f" "$B/$(printf %s "$f" | md5 | cut -c1-8).bak"; git show "$b:$f" > "$S/hi-b"; git show "$t:$f" > "$S/hi-t"
  git merge-file -p "$f" "$S/hi-b" "$S/hi-t" > "$S/hi-m"; r=$?; [ $r -eq 0 ] || { echo "CONFLICT $x $f ($t)"; break; }
  cp "$S/hi-m" "$f"; echo "HEALED $x <- $t $f"
 done
done
