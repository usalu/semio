#!/bin/zsh
# 🔁️ The door test once more in the copy of trial.sh, with the texts of this folder's stage laid over it: outside/door-again.sh [pattern], from the checkout root
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; M=~/.local/share/semio/bounded-mirrors/turn-9; D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🚶️outside/🧪️tests/🟦️.ts'
python3 -I "$T/lay-wait-outside-stage.py" && cp -R ~/.local/share/semio/wait-outside-joint-CHECK-ONLY-stage/tree/ "$M/" && cd "$M" || exit 8
B=(~/Library/Caches/semio/runtimes/bun/*/bun); SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 exec perl -e 'alarm 400; exec @ARGV' $B[1] test "./$D" ${1:+-t "$1"}
