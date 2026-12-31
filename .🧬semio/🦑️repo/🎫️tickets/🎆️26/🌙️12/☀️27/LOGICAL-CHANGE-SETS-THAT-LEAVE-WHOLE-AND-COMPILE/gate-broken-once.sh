#!/bin/sh
# usage: gate-broken-once.sh [seconds until the mark is lifted=15] ; SYNC_STARTED=<ms> another start of the sync ; the broken set once on g1-m17, directly through one-job-past-a-mark.py, no repetition. Start it only on the word of remote-exec.
C="$(cd "$(dirname "$0")" && pwd)"; G="$C/🗑️generated"; W="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/one-job-past-a-mark.py"; cd "${C%/.🧬semio/*}" || exit 9
export SYNC_STARTED="${SYNC_STARTED:-1798222980050}"; D=$(python3 -c "import json;print(json.load(open('$G/gate-real-prepared.json'))['sources']['broken']['digest'])")
python3 -I "$W" g1-m17 "$HOME/.local/share/semio/rce-logs/20261231/gate-broken-2.log" "--lift-after=${1:-15}" -- sh "$C/worker-check.sh" gate-broken "🧰️framework" semio-framework-pack-json-member-index,semio-framework-pack-json,semio-framework-pack-json-core lib g1-m17 "$D"; r=$?
echo "$(date +%T) EXIT $r"; tail -5 "$HOME/.local/share/semio/rce-logs/20261231/gate-broken-2.log" | cut -c1-160; grep -aE "^error|EXIT|gate-probe|declined" "$G/gate-broken-check.log" | cut -c1-260 | head -12
