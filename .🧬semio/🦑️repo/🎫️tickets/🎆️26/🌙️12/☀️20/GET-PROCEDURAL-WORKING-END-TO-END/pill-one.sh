#!/bin/bash
# 1️⃣ Exactly one traced drag behind the gate, then its line: pill-one.sh <site> <name> <number>; "Evaluate again" is clicked when offered.
cd "$(dirname "$0")" || exit 1
PILL_EXTRA=--again ./pill-pair.sh "$1" "$2" "$3" 1 none
python3 -I pill-stale.py "🗑️generated/$2-$3"
