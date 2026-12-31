#!/bin/bash
# 🖐️ five.sh <asset> <stage>…: every named stage at 0, 0.25, 0.5, 0.75, 1 on one sheet each (🗑️generated/f10/p2-<asset>-<stage>.png), through f10's progress.sh (a proof slot).
T="$(cd "$(dirname "$0")/../.." && pwd)"; a="$1"; shift
for s in "$@"; do "$T/scripts/f10/progress.sh" "$a" "p2-$a-$s" "$s@0" "$s@0.25" "$s@0.5" "$s@0.75" "$s@1"; done
