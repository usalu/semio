#!/bin/bash
# map-one.sh <target>: builds one map test target (single-threaded front end) and runs it. Executables stay in the target directory.
# deep runs hoisted deep_retirement_budgets alone from the executable that root built.
[ "$2" = granted ] || { echo "$1: run under a capacity grant: repo capacity run --memory=2200 --language=en -- bash map-one.sh $1 granted"; exit 4; }
. /private/tmp/claude-501/s/239517105492/scratchpad/tests/map-env.sh "$1"
export GIS_BUILD_CORES=1; build=$L/map-build-$1.log; run=$L/map-run-$1.log
cargo_step() {
  for n in 1 2 3; do
    /usr/bin/time -l sh "$T/plain-cargo.sh" "$@" > "$build" 2>&1; c=$?
    [ $c -eq 0 ] && break; grep -aqE "^error(\[|: could)|^test result" "$build" && break; sleep 45
  done
  echo "cargo exit $c"; grep -a "maximum resident" "$build"
}
report() { grep -a "^test result" "$1" | awk '{p+=$4;f+=$6;i+=$8} END{print p+0" passed "f+0" failed "i+0" ignored"}'; grep -aE "\.\.\. FAILED|has overflowed|SIGABRT|SIGSEGV" "$1"; grep -a -A4 "panicked at" "$1" | cut -c1-400 | head -80; }
errors() { grep -aE "^error" -A10 "$build" | head -50 | cut -c1-240; }

if [ "$1" = rest ]; then
  cargo_step test -j 2 --no-fail-fast --manifest-path "$manifest" --workspace --exclude $P-gis2d --exclude $P-gis2d-unit-tests --exclude $P-gismap --exclude $P-mcp --exclude $P
  report "$build"; grep -aE "Running |^test result" "$build" | cut -c1-200
  [ $c -eq 0 ] || errors
  exit $c
fi

newest() { find "$out" -path '*/out/*' -type f -perm +111 -name "$crate-*" ! -name '*.*' -print0 2>/dev/null | xargs -0 ls -t 2>/dev/null | head -1; }
bin=$(newest)
if [ "$1" != deep ] || [ -z "$bin" ]; then
  cargo_step rustc -j 1 --profile test --manifest-path "$manifest" -p "$pkg" $kind --message-format=human -v -- -Z threads=1
  [ $c -eq 0 ] || { errors; exit 1; }
  bin=$(newest)
fi
[ -x "$bin" ] || { echo "no executable of $crate under $out"; exit 1; }
case $1 in
  root) filter="--skip deep_retirement_budgets";;
  deep) filter=deep_retirement_budgets;;
  framing) filter=framing_follows_the_neutral_fixture;;
  *) filter=;;
esac
[ -z "$3" ] || filter="$3"
( . "$T/env.sh"; cd "$GIS_COPY/$dir" && CARGO_MANIFEST_DIR="$PWD" "$bin" $filter > "$run" 2>&1 ); r=$?
echo "run $1 exit $r"; report "$run"; echo "executable: $bin"
exit $r
