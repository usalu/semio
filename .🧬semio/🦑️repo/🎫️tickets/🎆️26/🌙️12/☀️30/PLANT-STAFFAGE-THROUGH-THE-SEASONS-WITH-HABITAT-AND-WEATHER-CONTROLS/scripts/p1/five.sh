#!/bin/bash
# 🖐️ five.sh <asset> <stage> [flags like :plan or :200]: one stage at 0, 0.25, 0.5, 0.75 and 1 on one sheet T/🗑️generated/f10/p1-<asset>-<stage><flags>.png (through progress.sh, in a proof slot).
here="$(cd "$(dirname "$0")" && pwd)"
PW="${PW:-380}" exec "$here/../f10/progress.sh" "$1" "p1-$1-$2${3//:/-}" "$2@0$3" "$2@0.25$3" "$2@0.5$3" "$2@0.75$3" "$2@1$3"
