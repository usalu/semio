#!/bin/zsh
# 🔁️ Regenerates the candidate and runs one tool of the tool ticket on it through the slot limiter: `author-run.sh <tool.ts> [arguments...]`.
HERE=${0:A:h}
K=${HERE:h:h}
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
T=${T:A}
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$HERE" && python3 author-used-trombone.py $([ -f areas.json ] && echo areas.json) > /dev/null || exit 1
tool=$1
shift
cd "$T" && python3 "$K/slot.py" $BUN $tool --file "$HERE/🔣️.json" "$@"
