#!/bin/bash
# 🔭️ scales.sh <asset> <stage> [progress]: the fast sketch of one stage at 1:100, 1:200 and 1:500 in elevation and at 1:50 in plan → 🗑️generated/f04/<asset>-scales-<stage>.png
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/f04"; a="$1"; st="$2"; p="${3:-0.5}"; files=()
for s in 100 200 500; do "$T/scripts/f04/view.sh" "$a" "$st" "$p" elevation "$s" 1000 >/dev/null; mv "$G/$a-$st-$p.png" "$G/$a-$st-$p-$s.png"; files+=("$G/$a-$st-$p-$s.png"); done
"$T/scripts/f04/view.sh" "$a" "$st" "$p" plan 50 1000 >/dev/null; mv "$G/$a-$st-$p.png" "$G/$a-$st-$p-plan.png"; files+=("$G/$a-$st-$p-plan.png")
node "$T/scripts/f04/row.mjs" "$G/$a-scales-$st.png" 800 "${files[@]}" && rm "${files[@]}" && echo "$G/$a-scales-$st.png"
