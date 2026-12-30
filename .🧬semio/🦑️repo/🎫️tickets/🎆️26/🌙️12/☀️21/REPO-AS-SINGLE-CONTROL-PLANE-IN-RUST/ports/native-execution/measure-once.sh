#!/bin/sh
# ⚖️ One clean measurement after "MEASURE ON": build, tests, seal, bytes per field, inputs of the test targets, check against the sources: sh measure-once.sh <scratch folder> <round>
# The copy still carries the raised limit; it goes back before the next cut.
S=${1:?scratch folder}; round=${2:?round}; N=$(cd "$(dirname "$0")" && pwd); T=$(cd "$N/../.." && pwd); python=/private/tmp/claude-501/s/021920679700/scratchpad/testpy2/bin/python3
P="$S/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer"
step() { echo "== $1 $(date +%T)"; }
! pgrep -x rustc >/dev/null || { echo "a Rust build is running"; exit 3; }
[ ! -e "$S/trial-seal" ] || { echo "an older seal is in the way: $S/trial-seal"; exit 3; }
cd "$N" || exit 2
step build; sh "$S/b25.sh" "$round" || exit 1
step tests; FLOOR=13107200 STAGE=run sh "$T/one-at-a-time.sh" sh ./check.sh together "$round" all > "$S/logs/$round-run.out"; grep -E 'test result|FAILED|panicked' "$S/logs/$round-run.out"
step seal; LIMIT=1500 sh "$T/one-at-a-time.sh" sh "$S/seal.sh" "$round"; cat "$S/logs/seal.phases" "$S/logs/seal.stop" 2>/dev/null; grep -vE '^(Discovering|Reading manifests|Scanning|Putting)' "$S/logs/seal.out" | tail -40
graph=$(find "$S/trial-seal/g/native" -name '*.graph' -size +1M | head -1); [ -n "$graph" ] || { echo "no graph"; exit 1; }
step size; sh "$T/one-at-a-time.sh" "$python" -I "$N/seal-size.py" "$graph" | tee "$S/logs/seal-size.txt"
step drivers; sh "$T/one-at-a-time.sh" "$python" -I "$N/count-drivers.py" "$graph" "$P/🧬️schema/🔣️.json" | tail -20
step sources; sh "$T/one-at-a-time.sh" "$python" -I "$N/check-against-sources.py" "$S/tree" "$graph" "$S/logs/sources-check.json" "--compiled=/private/tmp/claude-501/s/021920679700/scratchpad/quiet/native-run" | tail -30
step end
