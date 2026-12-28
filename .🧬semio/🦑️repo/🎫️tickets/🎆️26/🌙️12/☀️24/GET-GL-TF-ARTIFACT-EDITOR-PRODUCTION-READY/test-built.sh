#!/bin/zsh
# 🏗️ Builds the test binaries of one crate first, so that the fleet can compile units and this machine reserves little memory, then runs each binary under its own memory grant. Arguments: the crate, then an optional test name filter. `TEST_MEMORY` sets the grant of the run in megabytes.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
crate=$1
filter=$2
out="$ticket/🗑️generated/tests"
mkdir -p "$out"
log="$out/$crate.log"
units="$out/$crate.units.json"
print "start $(date +%T)" > "$log"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- build -p $crate --tests --message-format=json-render-diagnostics > "$units" 2>> "$log"
code=$?
print "built $code $(date +%T)" >> "$log"
if (( code == 0 )); then
  binaries=("${(@f)$(python3 -I -c '
import json, sys
for line in open(sys.argv[1], encoding="utf-8"):
    if line.startswith("{"):
        unit = json.loads(line)
        if unit.get("reason") == "compiler-artifact" and unit.get("executable") and unit["profile"]["test"]:
            print(unit["executable"] + "\t" + unit["manifest_path"].rsplit("/", 1)[0])
' "$units")}")
  for row in $binaries; do
    print "run ${row%%$'\t'*}" >> "$log"
    ( cd "${row##*$'\t'}" && SEMIO_LANGUAGE=en CARGO_MANIFEST_DIR="$PWD" repo capacity run --memory=${TEST_MEMORY:-600} -- "${row%%$'\t'*}" --test-threads=1 $filter ) >> "$log" 2>&1 || code=1
  done
fi
print "status $code $(date +%T)" >> "$log"
exit $code
