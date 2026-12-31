#!/bin/zsh
# 🧱️ one-size-neighbours.sh: the gate's neighbour tests on the gate chain plus `a-request-with-one-size-is-refused-at-once-stage`, in one linked copy, booked at 900 MB.
T=${0:A:h}; R=$HOME/Documents/semio; S=$HOME/.local/share/semio; M="$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"
H='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests'; tests=()
for t in 🪫️declared-minimum 🚫️unfittable-request 🚫️never-fits 🚪️gate 🧾️blockers 🪢️ancestors 🗣️refusals 🧱️one-size-request; do [ -f "$R/$H/$t/🟦️.ts" -o $t = 🧱️one-size-request ] && tests+="$H/$t/🟦️.ts"; done
W=$(mktemp -d "${TMPDIR:-/tmp}/one-size.XXXXXX"); BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
mkdir "$W/green"; cp -R "$S/gate-chain-and-mark-union-stage/tree" "$W/green/tree"; cp -R "$S/a-request-with-one-size-is-refused-at-once-stage/tree/." "$W/green/tree/"
export BOUNDED_NO_WRITE="$R" BOUNDED_WRITE_STILL="$R/.cache" SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
"$M/no-write-to-live.sh" python3 -I "$M/trial-59-41/trial-mirror.py" "$W/green" "$W/mirror" $tests || exit 2
(cd "$W/mirror" && python3 -I "$T/bounded.py" --memory=900 --minutes=10 -- nice -n 5 "$BUN" test ${tests/#/./}); c=$?; echo "neighbours exit $c"
"$M/no-write-to-live.sh" rm -rf "${W:?}"
