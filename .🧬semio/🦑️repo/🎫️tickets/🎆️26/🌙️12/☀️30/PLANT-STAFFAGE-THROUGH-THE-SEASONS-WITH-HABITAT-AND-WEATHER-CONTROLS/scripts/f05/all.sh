#!/bin/bash
# 🎟️ all.sh <letters> <check|no-check> <asset…>: queues the proof of each asset at once through f05/proof.sh; the findings land in 🗑️generated/f05/<asset>.proof.txt.
T="$(cd "$(dirname "$0")/../.." && pwd)"; letters="$1"; mode="$2"; shift 2; cd /Users/ueli/Documents/semio || exit 1
for asset in "$@"; do rm -f "$T/🗑️generated/f05/$asset.proof.txt"; nohup "$T/scripts/f05/proof.sh" "$letters" "$mode" "$asset" > "$T/🗑️generated/f05/$asset.proof.txt" 2>&1 & sleep 0.3; done
