#!/usr/bin/env bash
# 🪟️ Waits for the window of a large compile unit, read from the scheduler's own state: `open` returns when a growth of at least 4000 MB waits, `through` when for 120 s no such growth waits and no compiler holds 1.5 GB.
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
large(){ repo capacity status 2>/dev/null | sed -n 's/^\[capacity\]   waiting [0-9a-f]* cargo-growth: wants [0-9]* job(s), \([0-9]*\) MB.*/\1/p' | awk '$1>=4000' | head -1; }
compiler(){ ps -axo rss=,command= | grep -v grep | grep -a -- '--crate-name ' | awk '$1>1572864' | head -1; }
quiet=0
while :; do
  growth="$(large)"
  case "$1" in
    open) [ -n "$growth" ] && { echo "$(date +%H:%M) large growth waits: $growth MB"; exit 0; };;
    through) if [ -z "$growth" ] && [ -z "$(compiler)" ]; then quiet=$((quiet+15)); else quiet=0; fi
      [ "$quiet" -ge 120 ] && { echo "$(date +%H:%M) through"; exit 0; };;
    *) echo "usage: $0 open|through" >&2; exit 2;;
  esac
  sleep 15
done
