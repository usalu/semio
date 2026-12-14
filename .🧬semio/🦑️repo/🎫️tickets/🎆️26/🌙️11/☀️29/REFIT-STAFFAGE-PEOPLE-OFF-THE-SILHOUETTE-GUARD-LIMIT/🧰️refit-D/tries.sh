#!/bin/zsh
# 🔁️ `try.sh` for several people inside one grant, one after the other: tries.sh "<scales>" <id>… prints each result under its name.
s="$1"; shift
for a in "$@"; do echo "#### $a"; zsh "${0:A:h}/try.sh" "$a" "$s"; done
