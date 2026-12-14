#!/bin/sh
# 🩹️ Three-way restores into each given live file what archivist commit 31ba7e906843 dropped from its parent (base HEAD, theirs HEAD~1), keeping every later edit; backs up the live file first.
B="$(dirname "$0")/🗑️generated/flight67-backup"; S="${TMPDIR:-/tmp}"; mkdir -p "$B"
for f in "$@"; do
  cp "$f" "$B/$(printf %s "$f" | md5 | cut -c1-8).bak"
  git show "HEAD:$f" > "$S/rd-base"; git show "HEAD~1:$f" > "$S/rd-theirs"
  git merge-file -p "$f" "$S/rd-base" "$S/rd-theirs" > "$S/rd-merged"; r=$?
  [ $r -eq 0 ] && cp "$S/rd-merged" "$f"; echo "$r $f"
done
