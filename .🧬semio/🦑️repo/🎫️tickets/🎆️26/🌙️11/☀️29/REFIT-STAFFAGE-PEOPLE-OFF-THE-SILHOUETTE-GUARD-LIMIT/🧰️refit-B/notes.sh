#!/bin/zsh
# 📝️ `notes.py` for people, inside a chain: notes.sh <id>…
source "${0:A:h}/env.sh"
python3 "$FB/notes.py" "$@"
