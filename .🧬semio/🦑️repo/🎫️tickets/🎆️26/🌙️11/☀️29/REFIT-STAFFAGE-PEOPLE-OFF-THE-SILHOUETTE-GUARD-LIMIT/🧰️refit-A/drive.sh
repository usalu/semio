#!/bin/zsh
# 🚚️ One long part of the proof of written people inside one grant, one after the other: drive.sh <matrix|modelcat> <id>… runs `prove.sh <id> <part>` for each.
source "${0:A:h}/env.sh"
part="$1"; shift
for a in "$@"; do zsh "$A/prove.sh" "$a" "$part"; done
