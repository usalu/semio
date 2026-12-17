#!/bin/zsh
# one cycle: re-port, repo-tool load check, dev-loop missing-export signal, replica queue
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
export SEMIO_CACHE_PLACEMENT=checkout
R="/Users/ueli/Library/Application Support/semio/fleet/entry/native/repo"
python3 -I "$T/report-lost-intent.py" 2>&1 | grep -v "^  merged\|^P merged" | cut -c1-230
"$R" leases status >/dev/null 2>&1; echo "leases status rc=$?"
newest=$(ls -td .cache/f/runs/*/ 2>/dev/null | head -1)
echo "newest run: $newest not-found lines: $(grep -a 'not found' "${newest}output.log" 2>/dev/null | wc -l | tr -d ' ')"
echo "dev missing-export lines: $(grep -a "not found\|does not provide an export\|Multiple exports" "$T/🗑️generated/d14-dev.txt" 2>/dev/null | tail -200 | wc -l | tr -d ' ')"
grep -a "not found\|does not provide an export\|Multiple exports" "$T/🗑️generated/d14-dev.txt" 2>/dev/null | tail -3 | cut -c1-250
"$R" replica status 2>&1 | grep -a "queued" | head -1 | cut -c1-160
