#!/bin/zsh
# 🧪️ The two tests of the store repair that were red at 09:48, alone in the copy turn-9: outside/store-trial.sh, from the checkout root
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; M=~/.local/share/semio/bounded-mirrors/turn-9
A='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/🌱️birth/🟦️.ts'; P='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/🧱️plain-store.test.ts'
"$T/no-write-to-live.sh" python3 -I "$T/turn-mirror.py" ~/.local/share/semio/a-plain-compiler-store-is-never-moved-stage "$M" "$A" "$P" || exit 8
mkdir -p "$M/.ts"; B=(~/Library/Caches/semio/runtimes/bun/*/bun); cd "$M" && for f in "$A" "$A" "$P"; do SEMIO_PRIVATE_REPOSITORY_PARENT="$M/.ts" SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 $B[1] test "./$f" 2>&1 | grep -v '^\[script\]' | cut -c1-500 | tail -22; done; echo DONE
