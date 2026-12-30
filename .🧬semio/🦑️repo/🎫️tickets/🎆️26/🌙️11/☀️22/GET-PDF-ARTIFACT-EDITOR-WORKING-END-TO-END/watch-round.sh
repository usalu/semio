#!/bin/sh
# 👀️ Ends when round <n> of check-held.sh ends, printing its errors: watch-round.sh <output file> <n>
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
while ! grep -qE "^(ROUND $2 EXIT|EXIT )" "$1"; do sleep 4; done
date; tail -3 "$1" | cut -c1-200; grep -aA9 -E "^error(\[|:)" "$T/🗑️generated/cargo/batch-check.log" | cut -c1-330 | head -170
