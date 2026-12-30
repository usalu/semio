#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off SEMIO_REPO_SELF_REINSTALL=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🟥️ typecheck-native-reds.sh stage|live [bun test arguments for one file]...: the files that were red on 29 December, one after the other, on the stage's mirror or on live, each under bounded.py. Run from the repository root.
D="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; T="$D/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; where="$1"; shift
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; R="$L/🌐️remote-execution"; P='🧰️framework/🔨️modules/🏃️process'
E='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests'
set -- "$R/🧪️tests/🧮️need-placement/🟦️.ts" "$R/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts" "$R/🧪️tests/🎟️lease/🟦️.ts" "$P/🧰️tools/🧪️tests/📖️registry/🟦️.ts" "$P/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts" "$E/🟦️.ts" "$L/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts" "$L/🔬️typecheck/🧪️tests/🟦️.ts"
if [ "$where" = stage ]; then W="$HOME/.local/share/semio/bounded-mirrors/typecheck-native-stage"; python3 -I "$T/trial-59-41/trial-mirror.py" "$HOME/.local/share/semio/typecheck-native-stage" "$W" "$@" || exit 8; else W="$PWD"; fi
cd "$W" || exit 8
B="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
for f in "$@"; do
 case "$f" in */🔬️typecheck/*) only='-t=DECLARATION DRIFT|native dry-run';; *) only='--timeout=120000';; esac
 python3 -I "$D/FAST-LANDINGS-AND-TESTS/bounded.py" --memory="${BOUNDED_MEMORY:-1024}" --minutes=10 -- nice -n 10 "$B" test --timeout 120000 "$only" "./$f"; echo "[check] $where $f: exit $?"
done
