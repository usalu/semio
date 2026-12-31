#!/bin/zsh
# 🧱️ prove-one-size.sh: the test of `a-request-with-one-size-is-refused-at-once-stage` on live's gate (must be red) and on the gate chain plus the stage (must be green), each in a linked copy, booked at 900 MB.
T=${0:A:h}; R=$HOME/Documents/semio; S=$HOME/.local/share/semio; M="$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; N=$S/a-request-with-one-size-is-refused-at-once-stage
TEST='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧱️one-size-request/🟦️.ts'
W=$(mktemp -d "${TMPDIR:-/tmp}/one-size.XXXXXX"); BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
mkdir -p "$W/red/tree/${TEST:h}"; cp "$N/tree/$TEST" "$W/red/tree/$TEST"; mkdir "$W/green"; cp -R "$S/gate-chain-and-mark-union-stage/tree" "$W/green/tree"; cp -R "$N/tree/." "$W/green/tree/"
export BOUNDED_NO_WRITE="$R" BOUNDED_WRITE_STILL="$R/.cache" SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
for x in red green; do
 "$M/no-write-to-live.sh" python3 -I "$M/trial-59-41/trial-mirror.py" "$W/$x" "$W/mirror-$x" "$TEST" || exit 2
 (cd "$W/mirror-$x" && python3 -I "$T/bounded.py" --memory=900 --minutes=5 -- nice -n 5 "$BUN" test "./$TEST"); echo "$x exit $?"
done
"$M/no-write-to-live.sh" rm -rf "${W:?}"
