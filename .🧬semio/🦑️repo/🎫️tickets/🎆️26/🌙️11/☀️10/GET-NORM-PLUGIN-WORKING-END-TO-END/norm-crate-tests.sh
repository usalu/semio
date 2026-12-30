#!/bin/sh
# 🧪️ norm-crate-tests.sh <norm> <crate …> [-- test filter …]: builds and runs the tests of single crates of one norm from live, without cargo; see norm-crate-tests.py.
# 🪶️ A crate is named by its end (checks, scene, editor-family) or `root`; the crates it needs are built once for all named ones. Goldens are compared, never written: a test program can only write into its scratch folder.
# 🧠️ It books per step, first for the libraries, then for each crate: what the step needed last time and a fifth (🗑️generated/crate-tests-memory.json); the first time 1,900 MB.
# 🔒️ The braces make the shell read the whole script before it starts: replacing the file never breaks a running call.
{
set -eu
here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 2 ] && [ "$2" != -- ] || { sed -n 's/^# //p' "$0" >&2; exit 2; }
[ ! -f "$here/🗑️generated/site-hold" ] || { cat "$here/🗑️generated/site-hold" >&2; exit 4; }
norm=$1; shift
crates=; while [ $# -gt 0 ] && [ "$1" != -- ]; do crates="$crates $1"; shift; done
[ $# -eq 0 ] || shift
cd "$here/../../../../../../.."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/norm-crate-tests.XXXXXX")
slots="$here/🗑️generated/typecheck-slots"; mkdir -p "$slots"; own=; slot=; mine=
trap 'rm -rf "$scratch"; [ -z "$slot" ] || rm -rf "$slot"; [ -z "$own" ] || rm -rf "$own"; [ -z "$mine" ] || rm -rf "$mine"' EXIT
trap '[ -z "${running:-}" ] || kill "$running" 2>/dev/null; exit 130' INT TERM
taken() { if [ -f "$1/pid" ] && ! kill -0 "$(cat "$1/pid" 2>/dev/null)" 2>/dev/null; then rm -rf "$1"; fi; mkdir "$1" 2>/dev/null && echo $$ > "$1/pid"; }
# 🚦️ Two test builds on the machine at a time, and each holds one of the three places of norm-typecheck.sh: both places or none, and only while a step really runs. One norm holds one place at most, so that the others get their turn.
free() { [ -z "$slot" ] || rm -rf "$slot"; [ -z "$own" ] || rm -rf "$own"; [ -z "$mine" ] || rm -rf "$mine"; slot=; own=; mine=; }
places() { while :; do
    taken "$slots/norm-$norm" && mine="$slots/norm-$norm"
    [ -z "$mine" ] || for place in tests tests-2 tests-3; do [ -z "$own" ] && taken "$slots/$place" && own="$slots/$place"; done
    [ -z "$own" ] || for n in 1 2 3 4; do [ -z "$slot" ] && taken "$slots/$n" && slot="$slots/$n"; done
    [ -z "$own" ] || [ -z "$slot" ] || return 0
    free; [ -n "${told:-}" ] || { told=1; echo "waiting: other crate tests or type checks run" >&2; }
    sleep 5
  done; }
quiet() { while [ -n "$(find "$here/🗑️generated/run-starting" -mmin -8 2>/dev/null)" ]; do sleep 5; done; }
# ⏳️ A step that has no memory after three minutes gives its places back and asks again.
step() { memory=$1; shift
  while :; do
    quiet; places; code=0; waited=0; rm -f "$scratch/started"; : > "$scratch/result"
    sh "$here/booked.sh" "$memory" 1 "$PWD/.venv/bin/python" -I -B "$here/norm-crate-tests.py" "$scratch" "$norm" "$@" </dev/null >"$scratch/result" 2>"$scratch/booking" &
    running=$!
    while kill -0 "$running" 2>/dev/null && [ ! -f "$scratch/started" ] && [ "$waited" -lt 60 ]; do sleep 3; waited=$((waited+1)); done
    if kill -0 "$running" 2>/dev/null && [ ! -f "$scratch/started" ]; then kill "$running" 2>/dev/null || true; wait "$running" 2>/dev/null || true; [ -f "$scratch/started" ] || { free; sleep 20; continue; }; fi
    wait "$running" || code=$?
    free; break
  done
  cat "$scratch/result"; }
booked() { "$PWD/.venv/bin/python" -I -B "$here/norm-crate-tests.py" "$scratch" "$norm" booking "$1"; }
worst=0
step "$(booked libraries)" libraries $crates; [ "$code" -eq 0 ] || worst=$code
[ "$code" -ne 0 ] || grep '^libraries:' "$scratch/booking" || { [ -s "$scratch/result" ] || { echo "NO RESULT, the libraries were not built (exit $code):"; tail -5 "$scratch/booking"; exit 3; }; }
[ -f "$scratch/base" ] && [ "$worst" -ne 3 ] || { [ -s "$scratch/result" ] || tail -5 "$scratch/booking"; exit 3; }
for crate in $crates; do
  memory=$(booked "$crate")
  step "$memory" tests "$crate" "$@"
  if [ ! -s "$scratch/result" ]; then
    echo "$crate: NO RESULT, ended from outside (exit $code) with $memory MB booked; the next call books more:"; tail -3 "$scratch/booking"; code=3
    "$PWD/.venv/bin/python" -I -B "$here/norm-crate-tests.py" "$scratch" "$norm" more "$crate" "$memory"
  fi
  [ "$code" -eq 0 ] || [ "$worst" -eq 1 ] || worst=$code
done
exit "$worst"
}
