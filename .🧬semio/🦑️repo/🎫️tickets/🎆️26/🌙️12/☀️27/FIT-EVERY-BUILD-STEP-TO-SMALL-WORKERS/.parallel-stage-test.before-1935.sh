#!/bin/sh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
export BOUNDED_NO_WRITE="$HOME/Documents/semio:/Users/Shared/semio-store:$HOME/.l:$HOME/.cache/semio/cas" BOUNDED_WRITE_STILL="$HOME/Documents/semio/.cache"
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🪢️ parallel-stage-test.sh <stage name> <test file>...: the same as bounded-stage-test.sh (same mirror, same refusals), but PARALLEL (default 3) files at a time, each with its own booking through bounded.py, and one line per file. The older text: light tests of a stage on this hub, on a linked mirror of live with the stage's text over it, one file after the other through bounded.py. The kernel refuses every write into live, the shared store, the overlays and the content store (a collector started in a copy once removed what belongs to others), and every reading of live's text of a changed file, so a test that leaves the copy fails instead of passing on live's text. No hub slot; only for files that need seconds, never for a banned one.
D="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; T="$D/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; stage="$1"; shift; case "$stage" in */*|"") echo "give the NAME of a stage, not a path"; exit 2;; esac; [ -f "$HOME/.local/share/semio/$stage/stage.json" ] || { echo "no such stage: $stage"; exit 2; }; W="$HOME/.local/share/semio/bounded-mirrors/$stage"
list=$(mktemp "${TMPDIR:-/tmp}/tests.XXXXXX"); for f in "$@"; do printf "repo stage test x -- '%s'\n" "$f" >> "$list"; done
python3 -I "$D/FAST-LANDINGS-AND-TESTS/check-banned.py" "$list"; banned=$?; rm "$list"; [ "$banned" -eq 0 ] || { echo "banned or not checked ($banned), nothing ran"; exit 5; }
"$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$HOME/.local/share/semio/$stage" "$W" "$@" || exit 8
printf "%s\0" "$@" | xargs -0 -n 7 -P 4 python3 -I "$T/leaves-the-copy.py" --stage="$HOME/.local/share/semio/$stage" "$W" || { echo "a test would run live's text of a changed file (above), nothing ran"; exit 7; }
BOUNDED_NO_READ=$(python3 -I -c 'import os,sys;t=sys.argv[1];l=os.path.realpath(sys.argv[2]);print(":".join(sorted(p for p in(os.path.join(l,os.path.relpath(os.path.join(a,f),t)) for a,_,fs in os.walk(t) for f in fs if not f.startswith("._")) if os.path.isfile(p))))' "$HOME/.local/share/semio/$stage/tree" "$HOME/Documents/semio"); if [ -n "$BOUNDED_NO_READ" ]; then export BOUNDED_NO_READ; else unset BOUNDED_NO_READ; fi
cd "$W" || exit 8; out=$(mktemp -d "${TMPDIR:-/tmp}/parallel.XXXXXX")
export D T out; : >"$out/result.txt"; printf '%s\0' "$@" | xargs -0 -n "${GROUP:-14}" -P "${PARALLEL:-3}" sh -c '
while [ -e "$HOME/.local/share/semio/hub-slots/quiet" ] && [ "$HUB_SLOT_QUIET_OK" != 1 ]; do sleep 15; done
python3 -I "$D/FAST-LANDINGS-AND-TESTS/bounded.py" --memory="${BOUNDED_MEMORY:-1024}" --minutes=20 -- "$T/one-after-another.sh" "$out" "$@" >>"$out/booking.txt" 2>&1; true' sh
cat "$out/result.txt"; worst=0; n=0; for e in "$out"/*.exit; do n=$((n+1)); c=$(cat "$e"); [ "$c" -gt "$worst" ] && worst=$c; done; echo "$n of $# files ran, worst exit $worst, logs $out"; [ "$n" -eq "$#" ] || exit 9; exit "$worst"
