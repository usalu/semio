#!/bin/sh
# lands every staged set after the hold: land.sh refuses a target that changed since staging
D="$(cd "$(dirname "$0")" && pwd)"
while IFS='|' read -r n f; do mkdir -p "$(dirname "$f")"; sh "$D/land.sh" "$D/$n" "$f" </dev/null; done < "$D/hold-lift-targets.txt"
