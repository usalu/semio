#!/bin/sh
# 🔂️ Starts the next round of check-held.sh and waits for its errors: next-round.sh <output file>
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; n=$(grep -c "^ROUND" "$1"); touch "$T/🗑️generated/cargo/again"
sh "$T/watch-round.sh" "$1" $((n + 1))
