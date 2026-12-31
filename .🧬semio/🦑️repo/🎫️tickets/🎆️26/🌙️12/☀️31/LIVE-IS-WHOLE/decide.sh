#!/bin/sh
# ⚖️ Writes the decisions of a table as blocker decisions, four at a time. Usage: sh decide.sh <table.tsv>; line: id, decision (or resolved), priority or -, duplicate of or -, ticket or -, note. Prints what did not go through.
export SEMIO_REPO_SELF_REINSTALL=off; T="$(printf '\t')"
if [ "$1" = --one ]; then
  IFS="$T" read -r i d p u t w <<L
$2
L
  if [ "$d" = resolved ]; then set -- resolve "$i" --resolution="$w" --agent=live-is-whole; else set -- triage "$i" --decision="$d" --note="$w" --agent=live-is-whole; [ "$p" = - ] || set -- "$@" --priority="$p"; [ "$u" = - ] || set -- "$@" --duplicate-of="$u"; fi
  [ "$t" = - ] || set -- "$@" --ticket="$t"
  o="$(repo --language=en blocker "$@" < /dev/null 2>&1)" && echo "ok $i" || echo "FAILED $i: $(echo "$o" | tail -2 | cut -c1-300)"; exit 0
fi
tr '\n' '\0' < "$1" | xargs -0 -n 1 -P 4 sh "$0" --one | sort
