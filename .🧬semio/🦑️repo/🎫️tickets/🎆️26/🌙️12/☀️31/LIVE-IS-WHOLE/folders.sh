#!/bin/sh
# 📦️ Lays the source folders in which a stage is compiled on a worker, one per owning workspace, one after the other, low priority, no compiler. Usage: sh folders.sh <stage name> <prefix> <list>; list: lines "<name>\t<workspace>\t<crate,crate>". Writes ~/.local/share/semio/<prefix>-<name>-folder and 🗑️generated/folder-<prefix>-<name>.log.
D="$(cd "$(dirname "$0")" && pwd)"; case "$3" in /*) L="$3";; *) L="$PWD/$3";; esac; cd "${D%/.🧬semio/*}" || exit 9; S="$HOME/.local/share/semio"; G="$D/🗑️generated"; F="$D/crate-folder-in-order.py"; T="$(printf '\t')"
while IFS="$T" read -r n w c; do
  nice -n 19 python3 -I "$F" "$w" "$c" "$S/$2-$n-folder" "--stage=$1" $FLAGS < /dev/null > "$G/folder-$2-$n.log" 2>&1; r=$?; echo "EXIT $r" >> "$G/folder-$2-$n.log"; echo "$n exit $r: $(tail -2 "$G/folder-$2-$n.log" | head -1 | cut -c1-200)"
done < "$L"
