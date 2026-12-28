#!/bin/bash
# Asks workers what `cache gc` WOULD remove (plan only: --dry-run is fixed here and the fleet operation is a query), the content store included, which is judged only when no area is named. Asks the machines in turn, each at most every five minutes, until one has answered; stops if an answer does not say that it was a dry run. Usage: content-store-plan.sh <machine>…
cd /Users/ueli/Documents/semio || exit 2; export SEMIO_REPO_SELF_REINSTALL=off
D="$(cd "$(dirname "$0")" && pwd)"; mkdir -p "$D/content-store-plan"
for turn in $(seq 60); do for m in "$@"; do f="$D/content-store-plan/$m.txt"
 nice -n 15 repo fleet run cache gc --dry-run --on="$m" --seconds=1200 --language=en > "$f" 2> "$f.err"; a=$?
 if grep -q '"code": "unavailable"\|no-idle-machine\|no ready checkout' "$f" "$f.err"; then echo "$(date +%T) $m $(grep -ho 'excluded by [a-z-]*[^)]*\|no ready checkout.*' "$f" "$f.err" | head -1 | cut -c1-140)"; continue; fi
 echo "PLAN $m exit $a $(date +%T) $(tail -3 "$f" | tr '\n' ' ' | cut -c1-600)"; grep -qi 'would\|dry' "$f" || echo "PLAN $m STOPPED: the answer does not say dry run"; exit
done; sleep 300; done
