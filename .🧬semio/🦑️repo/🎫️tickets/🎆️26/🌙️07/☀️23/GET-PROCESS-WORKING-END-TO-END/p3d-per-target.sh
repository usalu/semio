#!/bin/zsh
# 🎯️ Covers the Process3D workspace target by target: one `repo cargo` call per lib crate and test target, sequentially at parallelism 1. Reads 🗑️generated/p3d-targets.txt (`crate --lib` | `crate --test name`), appends `target<TAB>status<TAB>summary` to 🗑️generated/p3d-per-target.tsv, per-target logs in 🗑️generated/per-target/.
export SEMIO_CACHE_PLACEMENT=checkout
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; X=$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d
export SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
mkdir -p $G/per-target; cd "$X" || exit 2
free_gib(){ df -g "$R/.cache/b/r/m" | awk 'NR==2{print $4}'; }
{ grep -a "process3d_interaction_behavior" $G/p3d-targets.txt; grep -av "process3d_interaction_behavior" $G/p3d-targets.txt; } | while read crate kind name; do
  [ -n "$name" ] && id="$crate $kind $name" || id="$crate $kind"
  grep -aqF "$id	" $G/p3d-per-target.tsv 2>/dev/null && continue
  log=$G/per-target/${crate}${kind//-/}${name}.txt
  for attempt in 1 2 3 4 5 6; do
    until [ "$(free_gib)" -ge 8 ]; do sleep 20; done
    repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast -p $crate $kind $name > $log 2>&1; st=$?
    grep -aq "No space left on device" $log && continue
    grep -aq "NOT RUN (capacity" $log && { sleep 600; continue; }
    break
  done
  sum=$(grep -a "^test result" $log | sed 's/test result: //; s/; finished.*//' | paste -sd'|' -)
  [ -z "$sum" ] && sum=$(grep -a "NOT RUN\|^error" $log | head -1 | cut -c1-160)
  printf '%s\t%s\t%s\n' "$id" "$st" "$sum" >> $G/p3d-per-target.tsv
done
echo "p3d-per-target done $(date +%T)" >> $G/rust-gates-status.txt
