#!/usr/bin/env bash
# The stages that may go live in one step with b7, most wanted first: image-need on the rebased b7 (12 test files, then types), ready-live-reds, torn-snapshot-library.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
H="$(cd "$(dirname "$0")" && pwd)"; Q="$HOME/.local/share/semio"; K='🧰️framework/🛍️products/🦑️repo/🔨️modules'; R="$K/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
say(){ echo "== $1 exit $2 $(date +%H:%M:%S)"; [ "$2" -eq 0 ] || bad=1; }; bad=0
bash "$H/image-need-tests.sh"; say "image-need tests" $?
nice -n 15 repo stage typecheck "$Q/image-need-check-stage" --language en -- "$R/🟦️.ts" "$R/🧪️tests/💽️disk-recovery/image-need-stage.test.ts" "$R/🧪️tests/🔂️stage-attempts/🟦️.test.ts"; say "image-need types" $?
S="$Q/ready-live-reds-stage"
nice -n 15 repo stage test "$S" --language en -- "$R/🧪️tests/🌅️first-ready/🟦️.ts" "$R/🧲️fit/🧪️tests/🟦️.ts"; say "live-reds tests" $?
nice -n 15 repo stage typecheck "$S" --language en -- "$R/🧪️tests/🌅️first-ready/🟦️.ts" "$K/🤝️shared-worktree/🧩️missing-half/📜️script.ts"; say "live-reds types" $?
T="$Q/torn-snapshot-library-stage"
nice -n 15 repo stage test "$T" --language en -- "$R/🪂️sealed-fallback/🧪️tests/🟦️.ts"; say "torn library tests" $?
nice -n 15 repo stage typecheck "$T" --language en -- "$R/🪂️sealed-fallback/🟦️.ts" "$R/🪂️sealed-fallback/🧪️tests/🟦️.ts"; say "torn library types" $?
exit $bad
