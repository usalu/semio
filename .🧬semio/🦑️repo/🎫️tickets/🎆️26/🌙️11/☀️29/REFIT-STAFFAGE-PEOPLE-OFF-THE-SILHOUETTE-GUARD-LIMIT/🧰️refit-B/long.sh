#!/bin/zsh
# 🐢️ One long part of the proof for several written people inside the grant of its caller, one after the other: long.sh matrix|modelcat <id>… (`prove.sh <id> <part>`).
source "${0:A:h}/env.sh"
part="$1"; shift
for a in "$@"; do zsh "$FB/prove.sh" "$a" "$part"; tail -2 "$GEN/proof/$a.txt" | head -1 | cut -c1-200; done
