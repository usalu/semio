#!/bin/zsh
# 🧪️ All tests of the two waiting-small stages, one after the other, in the copy turn-9: outside/all-again.sh, from the checkout root
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; M=~/.local/share/semio/bounded-mirrors/turn-9; files=("${(@f)$(<"$T/wait-outside-tests.txt")}")
"$T/no-write-to-live.sh" python3 -I "$T/turn-mirror.py" ~/.local/share/semio/wait-outside-joint-CHECK-ONLY-stage "$M" $files || exit 8
"$T/no-write-to-live.sh" python3 -I "$T/own-leases.py" "$M"; "$T/no-write-to-live.sh" python3 -I "$T/own-packages.py" "$M"
B=(~/Library/Caches/semio/runtimes/bun/*/bun); cd "$M" && for f in $files; do echo "== ${f[-90,-1]}"; SEMIO_PRIVATE_REPOSITORY_PARENT=/private/tmp/sg SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 5 perl -e 'alarm 400; exec @ARGV' $B[1] test "./$f" 2>&1 | grep -v '\[script\]' | grep -E '^RepoError|^[A-Za-z]*[Ee]rror|Expected|Received|^\(fail\)| pass$| fail$' | cut -c1-300 | tail -25; done; echo DONE
