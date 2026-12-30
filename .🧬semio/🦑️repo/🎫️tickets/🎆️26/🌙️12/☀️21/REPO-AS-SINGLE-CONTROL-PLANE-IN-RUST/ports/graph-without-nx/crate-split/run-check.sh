#!/bin/zsh
# Checks and tests the crate split on a fresh compile copy of live: first the split alone, then with the assemble repair. Run only with the build slot.
# usage: zsh a571-split-check.sh [split|repair|all]   (default all; `repair` alone reuses the copy of an earlier `split` run)
S=/private/tmp/claude-501/s/021920679700/scratchpad
LIVE=/Users/ueli/Documents/semio
cd $LIVE || exit 2
T=$(print -r -- .🧬semio/🦑*/🎫*/🎆*26/🌙*12/☀*21/REPO-AS-SINGLE*)
X="$LIVE/$T/ports/graph-without-nx/crate-split"
C=$S/a571-copy
B=$S/quiet/native-a571
G="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph"
FLOOR=14155776
STAGE=${1:-all}
crates=(semio-framework-repo-graph-native-stage semio-framework-repo-graph-input-precision semio-framework-repo-graph-inputs semio-framework-repo-graph-producer)
packages=(); for c in $crates; do packages+=(-p $c); done
free() { df -k /System/Volumes/Data | awk 'NR==2{print $4}' }
drop_programs() { [[ -d $B ]] && find $B -type f -perm -u+x -path '*/deps/*' ! -name '*.dylib' -delete }
failed=()
# guarded <name> <command…>: its own process group, ended when the host disk reaches the floor
guarded() {
  local name=$1; shift
  (( $(free) < FLOOR )) && { echo "$name: not started, $(free) KiB free"; exit 3 }
  perl -e 'setpgrp(0,0); exec @ARGV or die' "$@" > $S/a571-$name.log 2>&1 &
  local pid=$!
  while kill -0 $pid 2>/dev/null; do
    if (( $(free) < FLOOR )); then kill -TERM -- -$pid; wait $pid; drop_programs; echo "$name: stopped at the disk floor, $(free) KiB free"; exit 3; fi
    sleep 10
  done
  wait $pid; local code=$?
  echo "$name exit=$code free=$(free) at $(date +%H:%M) log=$S/a571-$name.log"
  grep -E "^test result|panicked|^test .*FAILED" $S/a571-$name.log | cut -c1-200 | head -30
  if (( code )); then grep -E "^error" -A14 $S/a571-$name.log | cut -c1-240 | head -60; failed+=($name); fi
  return $code
}
round() {
  local name=$1
  guarded $name-check $S/build.sh check --offline --tests $packages -p semio-framework-repo-cli || return 1
  guarded $name-test-graph $S/build.sh test --offline --no-fail-fast $packages
  drop_programs
  guarded $name-test-cli $S/build.sh test --offline --no-fail-fast -p semio-framework-repo-cli --lib
  drop_programs
  echo "$name: lock $(cmp -s $C/Cargo.lock $S/a571-$name.lock && echo unchanged || echo CHANGED by cargo)"
}
apply() {
  ( cd $C && patch -p1 --forward --no-backup-if-mismatch < "$X/$1" > $S/a571-patch.log ) || { echo "$1 does not apply"; grep -i -B2 fail $S/a571-patch.log; exit 1 }
}
mount | grep -q "on $S/quiet " || { echo "quiet image not mounted"; exit 2 }
if [[ $STAGE != repair ]]; then
  zsh $S/a571-merge.sh > $S/a571-merge.log 2>&1 || { tail -20 $S/a571-merge.log; exit 1 }
  [[ -d "$C/$G/🧱️native-stage" ]] && echo "split is already on live" || apply crate-split.patch
  grep -q "fn replay_admitted" "$C/$G/🏭️native-producer/targets.rs" || apply ../cacheable-outputs/cacheable-outputs.patch
  [[ -z "$(find $C -type l | head -1)" ]] || { echo "the copy holds a link"; exit 1 }
  mkdir -p $S/a571-tmp
  cp $C/Cargo.lock $S/a571-split.lock
  round split
fi
if [[ $STAGE != split ]]; then
  (( ${#failed} )) && [[ $STAGE == all ]] && { echo "repair not tried: the split alone failed in $failed"; exit 1 }
  [[ -f "$C/$G/🎯️input-precision/shared-host.json" ]] || apply assemble-repair-on-split.patch
  cp $C/Cargo.lock $S/a571-repair.lock
  round repair
fi
echo "dependency files naming the live tree: $(find $B -name '*.d' -exec grep -l "$LIVE/" {} + 2>/dev/null | wc -l | tr -d ' ')"
(( ${#failed} )) && { echo "failed: $failed"; exit 1 }
echo "all passed"
