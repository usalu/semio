#!/bin/zsh
# 🧪️ Runs the two tests of the waiting-outside stage once in a light copy of its own: outside/trial.sh [test name pattern], from the checkout root
R="$PWD"; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; M=~/.local/share/semio/bounded-mirrors/turn-9
W='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🧪️tests/🟦️.ts'; D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🚶️outside/🧪️tests/🟦️.ts'
"$T/no-write-to-live.sh" python3 -I "$T/turn-mirror.py" ~/.local/share/semio/wait-outside-joint-CHECK-ONLY-stage "$M" "$W" "$D" || exit 8
B=(~/Library/Caches/semio/runtimes/bun/*/bun); cd "$M" && for f in "$W" "$D"; do BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_SELF_REINSTALL=off nice -n 10 $B[1] test "./$f" ${1:+-t "$1"} 2>&1 | cut -c1-900; done
