#!/bin/zsh
H="${0:A:h}"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$H" && $BUN measure-street-court-house.ts "$H/${DOC:-🔣️.json}" "$@"
