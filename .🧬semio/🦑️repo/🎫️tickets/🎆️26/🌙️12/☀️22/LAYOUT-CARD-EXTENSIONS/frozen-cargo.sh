#!/bin/sh
# 🧊️ Native cargo check or test of the Layout crates inside the frozen workspace, after laying our sources over it: frozen-cargo.sh check|test [crate…]. Runs queue behind each other and behind the component build. TEST_ARGS holds arguments for the test program.
[ -n "$FROZEN_SLOT" ] || { export FROZEN_SLOT=1; exec lockf -k "$HOME/.lfb/slot" sh "$0" "$@"; }
sh "$(dirname "$0")/frozen.sh" > /dev/null
T=$(cd "$(dirname "$0")" && pwd -P); LIVE=$(cd "$T/../../../../../../.." && pwd -P); F="$HOME/.lfz"; VERB=$1; shift
LAYOUT="✏️s/🔌️plugins/📏️layout"; LOG="$T/🗑️generated/frozen-$VERB-$(date +%H%M%S).log"; cd "$F" || exit 1
B=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$B"):$PATH" SEMIO_WORKSPACE_ROOT="$F" REPO_ROOT="$F" SEMIO_LANGUAGE=en SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$LIVE/.cache" SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT="$LIVE"
ALL=$*; [ -n "$ALL" ] || ALL=$(find "$LAYOUT" -name Cargo.toml -not -path '*/node_modules/*' -exec grep -hm1 '^name' {} + | cut -d'"' -f2 | grep '^semio-s-artifact-layout-' | grep -v 'layout-layout-page-drawing$' | sort -u)
# One fixed selection for the three editor test packages: another selection means other crate features and hundreds of recompiled crates.
case "$ALL" in *layout-editor-*tests*) P=semio-s-artifact-layout-layout-editor; ALL="$P-tests $P-commands-tests $P-transform-tests";; esac
FLAGS=$(for p in $ALL; do printf ' -p %s' "$p"; done)
case $VERB in lib) ARGS="check --keep-going$FLAGS";; check) ARGS="check --tests --keep-going$FLAGS";; test) ARGS="test --no-fail-fast$FLAGS";; *) exit 2;; esac
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_STRIP=none
START=$(date +%s)
repo --language=en cargo --store=shared --configuration=prototype -- $ARGS --manifest-path "$LAYOUT/🗿️artifacts/📏️layout/Cargo.toml" ${TEST_ARGS:+-- $TEST_ARGS} > "$LOG" 2>&1 & RUN=$!
# repo cargo mistakes failed tests for a memory shortage and repeats the whole run without end: stop at its first repetition after results.
while kill -0 $RUN 2>/dev/null; do sleep 5; R=$(grep -an "^test result" "$LOG" | head -1 | cut -d: -f1); A=$(grep -an "running the build again" "$LOG" | tail -1 | cut -d: -f1); [ -z "$R" ] || [ -z "$A" ] || [ "$A" -lt "$R" ] || { pkill -INT -P $RUN; kill -INT $RUN; sleep 3; pkill -9 -P $RUN; kill -9 $RUN; }; done 2>/dev/null
wait $RUN; CODE=$?
echo "$VERB exit $CODE at $(date +%T) $LOG"; grep -aoE 'could not compile `[^`]+`' "$LOG" | sort -u
grep -aE '^error(\[|:)' -A3 "$LOG" | grep -vE '^--$|^ *\|$' | cut -c1-260 | head -50
grep -a '^test result' "$LOG" | awk '{p+=$4;f+=$6} END{print "passed",p+0,"failed",f+0}'; grep -aE '^test .*FAILED|panicked at' "$LOG" | sort -u | cut -c1-220 | head -60
