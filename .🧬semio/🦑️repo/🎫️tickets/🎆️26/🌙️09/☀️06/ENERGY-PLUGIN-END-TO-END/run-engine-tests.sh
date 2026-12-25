#!/bin/sh
# Runs the energy engine tests one crate after the other and prints one result line per crate.
# usage: [JOBS=1] run-engine-tests.sh LOG_DIRECTORY [crate ...]   (crate names without the common prefix; default: all below)
set -u
logs=${1:?absolute log directory}; shift
cd "$(dirname "$0")/../../../../../../.." || exit 1
mkdir -p "$logs"
plugin='✏️s/🔌️plugins/🔋️energy'
[ $# -gt 0 ] || set -- model schedule results economics output comfort sizing coils zone-hvac zone-air precompute kernel sim-retirement sim-restore sim-unit-tests sim bestest
failed=0
for crate in "$@"; do
  [ -e .cache/energy-goal/no-cargo ] && { echo "paused by no-cargo before $crate"; exit 3; }
  log="$logs/$crate.log"; begin=$(date +%s)
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism="${JOBS:-1}" -- test --no-fail-fast --manifest-path "$plugin/Cargo.toml" -p "semio-s-plugin-energy-engine-$crate" --jobs "${JOBS:-1}" >"$log" 2>&1
  code=$?; [ $code -eq 0 ] || failed=$((failed + 1))
  counts=$(grep -aE '^test result:' "$log" | awk '{p+=$4; f+=$6; i+=$8} END {printf "%d passed, %d failed, %d ignored", p, f, i}')
  echo "$(date +%T) $crate exit $code: $counts, $(($(date +%s) - begin)) s"
  grep -aE '^test .* FAILED$' "$log" | sort -u | head -20
  LC_ALL=en_US.UTF-8 grep -aE ': error(\[E[0-9]+\])?:' "$log" | grep -avE 'xcrun|cache file' | sort -u | cut -c1-300 | head -12
done
echo "crates with a failure: $failed"
exit $failed
