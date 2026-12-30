#!/bin/bash
# ✏️ sketch.sh <asset> <scale> <stage> <name> [view] [window|-] [snow]: 🗑️generated/m10/<name>.png via sketch.ts and Quick Look.
d="$(cd "$(dirname "$0")" && pwd)"; G="$d/../../🗑️generated/m10"
node "$d/sketch.ts" "$1" "$2" "$3" "$G/$4.svg" "${5:-elevation}" "${6:--}" "$7" >/dev/null && qlmanage -t -s 1600 -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && rm "$G/$4.svg" && echo "$G/$4.png"
