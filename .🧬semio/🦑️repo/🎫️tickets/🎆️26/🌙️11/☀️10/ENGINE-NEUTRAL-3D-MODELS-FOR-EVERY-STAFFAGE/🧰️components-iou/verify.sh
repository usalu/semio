#!/bin/bash
# ✅️ One capacity request for the per-asset verification: guard measure (default pose and every pose), three-views rules and the catalog check CLI with volume rules.
# usage: repo capacity run --memory=1000 -- verify.sh <slug>...
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/../🗑️generated/components-iou"; mkdir -p "$G"
repo tools exec bun -- "$T/measure.ts" "$@" > "$G/guard.txt" 2>&1; echo "guard exit $?" >> "$G/guard.txt"
repo tools exec bun -- "$T/three-views.ts" "$@" > "$G/three-views.txt" 2>&1; echo "three-views exit $?" >> "$G/three-views.txt"
"$T/check.sh" "$@" > "$G/check.txt" 2>&1
echo "verify done" >> "$G/check.txt"
