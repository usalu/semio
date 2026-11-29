#!/bin/zsh
# 🧪️ The trial round of several people, one after the other, for the background: tries.sh <id>… writes `$GEN/tries/<id>.txt` (notes regenerated first) and ends each with `END`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/tries"
for a in "$@"; do python3 "$A/notes.py" "$a" > /dev/null; { zsh "$A/try.sh" "$a" 2>&1 | cut -c1-420; echo END; } > "$GEN/tries/$a.txt"; done
