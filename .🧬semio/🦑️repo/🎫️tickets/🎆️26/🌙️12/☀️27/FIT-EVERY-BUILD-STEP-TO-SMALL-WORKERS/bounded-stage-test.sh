#!/bin/sh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
export BOUNDED_NO_WRITE="$HOME/Documents/semio" BOUNDED_WRITE_STILL="$HOME/Documents/semio/.cache"
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🪢️ bounded-stage-test.sh <stage name> <test file>...: light tests of a stage on this hub, on a linked mirror of live with the stage's text over it, one file after the other through bounded.py. No hub slot; only for files that need seconds, never for a banned one.
D="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; T="$D/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; stage="$1"; shift; case "$stage" in */*|"") echo "give the NAME of a stage, not a path"; exit 2;; esac; [ -f "$HOME/.local/share/semio/$stage/stage.json" ] || { echo "no such stage: $stage"; exit 2; }; W="$HOME/.local/share/semio/bounded-mirrors/$stage"
list=$(mktemp "${TMPDIR:-/tmp}/tests.XXXXXX"); for f in "$@"; do printf "repo stage test x -- '%s'\n" "$f" >> "$list"; done
python3 -I "$D/FAST-LANDINGS-AND-TESTS/check-banned.py" "$list"; banned=$?; rm "$list"; [ "$banned" -eq 0 ] || { echo "banned or not checked ($banned), nothing ran"; exit 5; }
"$T/no-write-to-live.sh" python3 -I "$T/trial-59-41/trial-mirror.py" "$HOME/.local/share/semio/$stage" "$W" "$@" || exit 8
cd "$W" || exit 8; worst=0
for f in "$@"; do while [ -e "$HOME/.local/share/semio/hub-slots/quiet" ] && [ "$HUB_SLOT_QUIET_OK" != 1 ]; do sleep 15; done; python3 -I "$D/FAST-LANDINGS-AND-TESTS/bounded.py" --memory="${BOUNDED_MEMORY:-2048}" --minutes=10 -- "$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test --timeout 120000 "./$f"; c=$?; echo "[check] $f: exit $c"; [ "$c" -gt "$worst" ] && worst=$c; done; exit "$worst"
