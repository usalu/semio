#!/bin/zsh
# 🧊️ Builds the test binaries of one crate in the warm overlay of `repo stage cargo`, a copy of the tree that incoming changes do not reach, then runs each binary under its own memory grant. Arguments: the crate, then an optional test name filter. `TEST_MEMORY` sets the grant of the run in megabytes, `TEST_WORKSPACE` names the folder of the Cargo workspace (for example `🌎️hub`).
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
crate=$1
filter=$2
out="$ticket/🗑️generated/tests"
stage=~/semio-gltf-work/stage
faults="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🚨️faults/🦀️.rs"
mkdir -p "$out"
rm -rf "$stage"
SEMIO_LANGUAGE=en repo land checkout "$stage" "$faults" > /dev/null || exit 2
log="$out/$crate.log"
units="$out/$crate.units.json"
print "start $(date +%T)" > "$log"
SEMIO_LANGUAGE=en repo stage cargo "$stage" --store=shared --configuration=prototype -- build ${TEST_WORKSPACE:+--manifest-path=$TEST_WORKSPACE/Cargo.toml} -p $crate --tests --message-format=json-render-diagnostics > "$units" 2>> "$log"
code=$?
print "built $code $(date +%T)" >> "$log"
if (( code == 0 )); then
  python3 -I -c '
import json, sys
for line in open(sys.argv[1], encoding="utf-8"):
    if line.startswith("{"):
        unit = json.loads(line)
        if unit.get("reason") == "compiler-artifact" and unit.get("executable") and unit["profile"]["test"]:
            print(unit["executable"] + "\t" + unit["manifest_path"].rsplit("/", 1)[0])
' "$units" | while IFS=$'\t' read -r binary folder; do
    print "run $binary in $folder" >> "$log"
    SEMIO_LANGUAGE=en repo capacity run --memory=${TEST_MEMORY:-600} -- /bin/sh -c 'cd "$1" && CARGO_MANIFEST_DIR="$1" exec "$2" --test-threads=1 $3' run "$folder" "$binary" "$filter" >> "$log" 2>&1 < /dev/null || code=1
  done
fi
print "status $code $(date +%T)" >> "$log"
grep -nE '^ +(left|right): |panicked at|assembly:|^test |^error|^status|^built' "$log" | tail -n 30 | cut -c1-500
exit $code
