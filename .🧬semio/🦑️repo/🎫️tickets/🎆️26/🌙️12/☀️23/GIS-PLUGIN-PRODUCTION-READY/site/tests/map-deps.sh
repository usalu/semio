#!/bin/bash
# map-deps.sh <target>: compiles only the dependencies of one map test target, without a grant, and stops cargo when the test crate itself starts
. /private/tmp/claude-501/s/239517105492/scratchpad/tests/map-env.sh "$1"
case $1 in rest|deep|framing) echo "$1 needs no dependency pass"; exit 0;; esac
export GIS_BUILD_CORES=4; left() { df -k "$HOME" | awk 'NR==2{print int($4/1048576)}'; }; log=$L/map-deps-$1.log
# the processes this script started, and no others: the target directory is shared
tree() { local child; for child in $(pgrep -P $1); do echo $child; tree $child; done; }
for n in 1 2 3 4 5 6; do
  sh "$T/plain-cargo.sh" rustc -j 4 --profile test --manifest-path "$manifest" -p "$pkg" $kind --message-format=human -v -- -Z threads=1 > "$log" 2>&1 & job=$!
  while kill -0 $job 2>/dev/null; do
    if grep -aqE "Running \`[^ ]*rustc --crate-name $crate .* --test " "$log"; then own=$(tree $job); kill $job $own 2>/dev/null; wait $job; echo "deps of $1 done"; exit 0; fi
    if [ "$(left)" -lt 8 ]; then own=$(tree $job); kill $job $own 2>/dev/null; wait $job; echo "stopped: $(left) GiB free, below the 8 GiB floor"; exit 5; fi
    sleep 2
  done
  wait $job; c=$?; echo "try $n ended $c"
  grep -aqE "^error(\[|: could)" "$log" && { grep -aE "^error" -A10 "$log" | head -40 | cut -c1-240; exit 1; }
  [ $c -eq 0 ] && exit 0; sleep 30
done
exit 1
