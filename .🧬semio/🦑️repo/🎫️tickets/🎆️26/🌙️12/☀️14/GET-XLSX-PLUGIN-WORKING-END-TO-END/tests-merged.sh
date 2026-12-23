#!/bin/zsh
# 🧪️ Runs the tests of the merged stage in groups of eight packages and deletes each group's test binaries, so disk use stays level. Usage: tests-merged.sh [first group] [last group]   Logs: 🗑️generated/laws-m<group>.log
T=${0:A:h}; P=/private/tmp/claude-501/s/120007659144/scratchpad; own=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-merged
export OWN=xlsx-merged JOBS=${JOBS:-3} CARGO_PROFILE_DEV_DEBUG=0
packages=(${(f)"$(sed -n 's/^    "\(.*\)",*$/\1/p' "$T/xlsx-packages-next.txt")"}); size=8; groups=$(( (${#packages} + size - 1) / size ))
worst=0
for g in {${1:-1}..${2:-$groups}}; do
  args=(); for p in ${packages[$(( (g-1)*size+1 )),$(( g*size ))]}; do args+=(-p $p); done
  "$T/xlsx-native.sh" m$g $P/features-large /Users/ueli/.l/3f08/xlsx-next test --no-fail-fast $args; code=$?
  [ $code -eq 143 -o $code -eq 137 ] && { echo "group $g/$groups: CANCELLED (exit $code), no verdict"; worst=$code; continue; }
  [ $code -ne 0 ] && worst=$code
  log="$T/🗑️generated/laws-m$g.log"
  echo "group $g/$groups: $(grep '^test result' "$log" | awk '{p+=$4; f+=$6; i+=$8} END {print p+0" passed, "f+0" failed, "i+0" ignored"}'), $(grep -cE '^error(\[|: could not)' "$log") compile errors"
  grep -E '^test .*FAILED' "$log" | grep -v '^test result' | cut -c1-170
  for p in ${packages[$(( (g-1)*size+1 )),$(( g*size ))]}; do find "${own:?}/build/debug/build/${p:?}" -type f -perm +111 -size +1M -path '*/out/*' ! -name '*.rlib' ! -name '*.dylib' ! -name '*.rmeta' -delete 2>/dev/null; done
done
exit $worst
