#!/bin/sh
# 🕵️ norm-read-audit.sh <norm> [full]: runs the read audit of the not yet installed law over one norm, from live, without cargo and without changing live; see norm-read-audit.py.
# ⏱️ Like the law it stops starting new leaves after 60 s and prints how many it left out; `full` tries every leaf of every document, for a nightly or manual run.
# 🧾️ Prints each finding as unit, path, document and the edit that changed the result; all lines stay in 🗑️generated/rustB-read-audit-<norm>.txt.
# 🚦️ One at a time, in the single test slot of norm-crate-tests.sh, booked like it; waits while a norm run is starting.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
[ $# -eq 1 ] || [ "${2:-}" = full ] || { sed -n 's/^# //p' "$0" >&2; exit 2; }
norm=$1; began=$(date +%s)
cd "$here/../../../../../../.."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/norm-read-audit.XXXXXX")
if [ "${2:-}" = full ]; then : > "$scratch/full"; fi
slots="$here/🗑️generated/typecheck-slots"; mkdir -p "$slots"; own=; slot=
trap 'rm -rf "$scratch"; [ -z "$slot" ] || rm -rf "$slot"; [ -z "$own" ] || rm -rf "$own"' EXIT
trap 'exit 130' INT TERM
taken() { if [ -f "$1/pid" ] && ! kill -0 "$(cat "$1/pid" 2>/dev/null)" 2>/dev/null; then rm -rf "$1"; fi; mkdir "$1" 2>/dev/null && echo $$ > "$1/pid"; }
# 🚦️ One test build on the machine at a time, and it holds one of the two places of norm-typecheck.sh.
until taken "$slots/audit"; do [ -n "${told:-}" ] || { told=1; echo "waiting: another crate test runs (pid $(cat "$slots/audit/pid" 2>/dev/null))" >&2; }; sleep 5; done; own="$slots/audit"
while [ -z "$slot" ]; do for n in 1 2 3; do [ -z "$slot" ] && taken "$slots/$n" && slot="$slots/$n"; done; [ -n "$slot" ] || sleep 5; done
quiet() { while [ -n "$(find "$here/🗑️generated/run-starting" -mmin -8 2>/dev/null)" ]; do sleep 5; done; }
step() { memory=$1; shift; quiet; code=0; : > "$scratch/result"
  repo capacity run --memory="$memory" --cpu=1 --language=en -- "$PWD/.venv/bin/python" -I -B "$here/norm-read-audit.py" "$scratch" "$norm" "$@" </dev/null >"$scratch/result" 2>"$scratch/booking" || code=$?
  cat "$scratch/result"; }
booked() { "$PWD/.venv/bin/python" -I -B "$here/norm-read-audit.py" "$scratch" "$norm" booking "$1"; }
worst=0
crates=$("$PWD/.venv/bin/python" -I -B "$here/norm-read-audit.py" "$scratch" "$norm" crate)
rm -f "$here/🗑️generated/rustB-read-audit-$norm.txt"
step "$(booked libraries)" libraries $crates; [ "$code" -eq 0 ] || worst=$code
[ "$code" -ne 0 ] || grep '^libraries:' "$scratch/booking" || { [ -s "$scratch/result" ] || { echo "NO RESULT, the libraries were not built (exit $code):"; tail -5 "$scratch/booking"; exit 3; }; }
[ -f "$scratch/base" ] && [ "$worst" -ne 3 ] || { [ -s "$scratch/result" ] || tail -5 "$scratch/booking"; exit 3; }
for crate in $crates; do
  memory=$(booked "$crate")
  step "$memory" tests "$crate" rustb_audit --nocapture
  if [ ! -s "$scratch/result" ]; then
    echo "$crate: NO RESULT, ended from outside (exit $code) with $memory MB booked; the next call books more:"; tail -3 "$scratch/booking"; code=3
    "$PWD/.venv/bin/python" -I -B "$here/norm-read-audit.py" "$scratch" "$norm" more "$crate" "$memory"
  fi
  [ "$code" -eq 0 ] || [ "$worst" -eq 1 ] || worst=$code
done
echo "$norm: exit $worst after $(($(date +%s) - began)) s, waiting included"
exit "$worst"
