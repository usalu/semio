#!/bin/zsh
# usage: sweep.sh [first-shard] [last-shard]  resumable sweep of the model catalog, one shard at a time (each repo test-file takes its own capacity grant);
# the ledger (one JSON line per unit: sha-256 of the asset file, digest of the library, digest of the checking code, verdict, seconds) lives next to the report; a rerun repeats only what changed.
# starts no run while the website build holds the machine (the HOLD file of the release trial); detach with: nohup ./sweep.sh > sweep.log 2>&1 &
D="${0:A:h}"; T="${D:h}"
export SEMIO_STAFFAGE_MODEL_LEDGER="$T/📒️model-catalog-ledger.jsonl"
STATE="$T/🗑️generated/sonnet-model-catalog"; mkdir -p "$STATE"
R=/Users/ueli/Documents/semio; TESTS="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
count=$(ls -d "$R/$TESTS"/🧊️model-catalog-shard-* | wc -l | tr -d ' ')
first="${1:-1}"; last="${2:-$count}"
HOLD="${T#$R/}/🗑️generated/release-trial/HOLD"
cd "$R" || exit 1
for n in $(seq "$first" "$last"); do
  while [[ -f "$STATE/sweep.stop" || -f "$R/$HOLD" ]]; do
    [[ -f "$STATE/sweep.stop" ]] && { echo "stopped by sweep.stop before shard $n"; exit 0; }
    echo "shard $n waits: $HOLD exists ($(date -u +%FT%TZ))"; sleep 60
  done
  s=$(date +%s)
  route=test-file
  repo test-file --level=long "$TESTS/🧊️model-catalog-shard-$n/🥒️.feature" > "$STATE/shard-$n.log" 2>&1
  code=$?
  if ! grep -q '^\[test\] level=' "$STATE/shard-$n.log"; then
    echo "{\"shard\":$n,\"infrastructure\":\"repo test-file did not run the case, running the same unit code directly\",\"exit\":$code,\"at\":\"$(date -u +%FT%TZ)\"}" >> "$STATE/shards.jsonl"
    route=direct
    SEMIO_STAFFAGE_MODEL_ROUTE=direct "$D/run.sh" 1500 direct.ts "$n" > "$STATE/shard-$n.log" 2>&1
    code=$?
  fi
  echo "{\"shard\":$n,\"route\":\"$route\",\"exit\":$code,\"seconds\":$(( $(date +%s)-s )),\"at\":\"$(date -u +%FT%TZ)\"}" >> "$STATE/shards.jsonl"
done
echo "sweep done $first..$last"
