#!/bin/zsh
# 🔁️ `try.sh` for several people inside one grant, one after the other: tries.sh <id>… prints each result under its name.
for a in "$@"; do echo "#### $a"; zsh "${0:A:h}/try.sh" "$a"; done
