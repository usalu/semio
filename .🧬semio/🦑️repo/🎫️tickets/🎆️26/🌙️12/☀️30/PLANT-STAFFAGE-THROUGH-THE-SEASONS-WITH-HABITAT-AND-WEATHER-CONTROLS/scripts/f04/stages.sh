#!/bin/bash
# 🎞️ stages.sh <asset> <name> <tile px> <stage[@progress]…>: fast sketches of several stages in one row → 🗑️generated/f04/<name>.png
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/f04"; a="$1"; n="$2"; px="$3"; shift 3; files=()
for st in "$@"; do p="${st#*@}"; [ "$p" = "$st" ] && p=0.5; "$T/scripts/f04/view.sh" "$a" "${st%@*}" "$p" elevation 50 1400 >/dev/null; files+=("$G/$a-${st%@*}-$p.png"); done
node "$T/scripts/f04/row.mjs" "$G/$n.png" "$px" "${files[@]}" && rm "${files[@]}" && echo "$G/$n.png"
