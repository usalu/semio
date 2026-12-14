#!/bin/zsh
# 5️⃣ The keyers of the heel-to-toe family inside one grant: round5.sh <id>… prints per person the last measure and the trial copy line.
source "${0:A:h}/env.sh"
for a in "$@"; do echo "#### $a"; zsh "$G/key.sh" "$a" > "$GEN/log/key-$a.txt" 2>&1; tail -18 "$GEN/log/key-$a.txt"; done
