#!/bin/sh
# 🔎️ norm-typecheck.sh <norm> [crate …]: type check of one norm from live with rustc, against the libraries of the frozen state in the build folder; see norm-typecheck.py.
# 🪶️ Without crates it checks every crate with its tests; a crate is named by its end (checks, scene-diagrams, editor) or `root` and brings the crates it needs.
# 🧠️ It books 950 MB, the highest peak of all norms (EN 1995: 948 MB; with less the memory guard ends it), NORM_TYPECHECK_MEMORY lowers it, waits while two others run, and checks one crate at a time; the last line names the peak of this norm (EN 1999: 869 MB, EN 1992: 826 MB, EN 1996: 792 MB).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 1 ] || { sed -n 's/^# //p' "$0" >&2; exit 2; }
cd "$here/../../../../../../.."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/norm-typecheck.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
trap 'exit 130' INT TERM
# 🚦️ At most two checks at a time, so that a norm run always gets its memory.
slots="$here/🗑️generated/typecheck-slots"; mkdir -p "$slots"; slot=
while [ -z "$slot" ]; do
  for n in 1 2 3 4; do
    if [ -f "$slots/$n/pid" ] && ! kill -0 "$(cat "$slots/$n/pid" 2>/dev/null)" 2>/dev/null; then rm -rf "$slots/$n"; fi
    [ -z "$slot" ] && mkdir "$slots/$n" 2>/dev/null && { slot="$slots/$n"; echo $$ > "$slot/pid"; }
  done
  [ -n "$slot" ] || sleep 5
done
trap 'rm -rf "$scratch" "$slot"' EXIT
# 🥇️ A norm run (1,700 MB) that waits for its memory goes first, for at most ten minutes.
while [ -n "$(find "$here/🗑️generated/run-starting" -mmin -8 2>/dev/null)" ]; do sleep 5; done
tries=0; while [ "$tries" -lt 40 ] && sh "$here/booked.sh" --store && repo --language=en capacity status 2>/dev/null | grep -qE 'waiting [0-9a-f]+ command: wants 1 job\(s\), 1700 MB'; do sleep 15; tries=$((tries+1)); done
memory=${NORM_TYPECHECK_MEMORY:-950}; [ "$memory" -le 1000 ] || memory=1000
sh "$here/booked.sh" "$memory" 1 "$PWD/.venv/bin/python" -I -B "$here/en1990-typecheck.py" "$scratch" "$@" </dev/null >"$scratch/result" 2>"$scratch/booking" || code=$?
cat "$scratch/result"
[ -s "$scratch/result" ] || { echo "norm-typecheck: NO VERDICT, the check did not run or was ended (exit ${code:-0}):" >&2; tail -5 "$scratch/booking" >&2; exit 2; }
[ "${code:-0}" -le 1 ] || tail -5 "$scratch/booking" >&2
exit "${code:-0}"
