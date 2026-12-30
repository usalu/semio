#!/bin/sh
# 🧷️ Before a proof: when live moved under a stage, its generator builds it again, in landing order; the joined check stages follow. Exit 6 when a generator no longer fits, then nothing may run. Everything here runs under no-write-to-live.sh: it only writes stage folders. `all` builds again even when nothing moved.
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"
[ -n "$STAGES_LOCKED" ] || exec env STAGES_LOCKED=1 "$D/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh" sh "$D/rebuild-if-moved.sh" "$@"
if [ "$1" != all ]; then python3 -I "$D/stages-fit-live.py" && exit 0; fi
live() { python3 -I "$D/stages-fit-live.py" "$1" | grep -q '^LIVE'; }
while read -r g s; do live "$s" && continue; python3 -I "$D/$g.py" || { echo "GENERATOR NO LONGER FITS: $g"; exit 6; }; done <<L
fence-options-stage producer-knows-the-fence-stage
refusal-names-its-cause-stage refusal-names-its-cause-stage
workers-name-what-withholds-stage workers-name-what-withholds-stage
stage-typecheck-on-workers-stage stage-typecheck-on-workers-stage
ends-itself-stage a-run-that-ends-itself-is-not-finished-stage
crate-search-stage crate-search-says-unknown-stage
nx-folder-stage copies-have-their-own-nx-folder-stage
L
python3 -I "$D/truth-check-stages.py" || exit 6
python3 -I "$D/join-stages.py" scheduler-joined-CHECK-stage refusal-names-its-cause-stage workers-name-what-withholds-stage && python3 -I "$D/join-stages.py" stage-types-joined-CHECK-stage stage-typecheck-on-workers-stage && python3 -I "$D/join-stages.py" crate-search-joined-CHECK-stage a-run-that-ends-itself-is-not-finished-stage crate-search-says-unknown-stage || exit 6
python3 -I "$D/stages-fit-live.py" || exit 6
