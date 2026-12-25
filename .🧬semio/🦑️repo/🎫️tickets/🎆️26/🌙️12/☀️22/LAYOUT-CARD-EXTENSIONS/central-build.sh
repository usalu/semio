#!/bin/sh
# 🏗️ Builds or tests every package under the Layout plugin in the live tree, once for all lanes, and prints a short summary.
# central-build.sh check|test [crate ...]   (no crate: all Layout crates)
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../../../../.." && pwd)
VERB=$1; shift
cd "$ROOT" || exit 1
LAYOUT="✏️s/🔌️plugins/📏️layout"
MANIFEST="$LAYOUT/🗿️artifacts/📏️layout/Cargo.toml"
LOG="$HERE/🗑️generated/central-$VERB-$(date +%H%M%S).log"; ln -sf "$LOG" "$HERE/🗑️generated/central-latest.log"
names() { find "$LAYOUT" -name Cargo.toml -not -path '*/node_modules/*' -exec grep -hm1 '^name' {} + | cut -d'"' -f2 | grep '^semio-s-artifact-layout-' | grep -v 'layout-layout-page-drawing$' | sort -u; }
ALL=$*
[ -n "$ALL" ] || ALL=$(names)
FLAGS=$(for p in $ALL; do printf ' -p %s' "$p"; done)
case $VERB in check) ARGS="check --tests --keep-going$FLAGS";; test) ARGS="test --no-fail-fast$FLAGS";; *) echo "check or test"; exit 2;; esac
SEMIO_OFFLOAD=never repo --language=en cargo --store=shared --configuration=prototype -- $ARGS --manifest-path "$MANIFEST" > "$LOG" 2>&1
CODE=$?
echo "$VERB exit $CODE at $(date +%T)"
grep -aoE 'could not compile `[^`]+`' "$LOG" | sort -u
grep -aE '^error(\[|:)' -A2 "$LOG" | grep -vE '^--$|^ *\|$' | cut -c1-230 | head -60
grep -a '^test result' "$LOG" | awk '{p+=$4;f+=$6} END{print "passed",p+0,"failed",f+0}'
grep -aE '^test .*FAILED|panicked at' "$LOG" | sort -u | cut -c1-200 | head -40
