#!/bin/zsh
# 🔒️ One test file of the copy turn-9 under the strict write lock of the light line (the same program and the same settings): outside/under-the-lock.sh <file below the copy>…, from the checkout root. Prints the results and every writing the lock refused.
D="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; W=~/.local/share/semio/bounded-mirrors/turn-9; C=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
mkdir -p "$W/.ts/agent-sessions"; export SEMIO_PRIVATE_REPOSITORY_PARENT="$W/.ts" SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
export BOUNDED_WRITE_KILLS=1 BOUNDED_NO_WRITE="$HOME:/Users/Shared/semio-store" BOUNDED_WRITE_STILL="$W:$HOME/Documents/semio/.cache/scratch:$HOME/Library/Caches/semio/runtimes"
cd "$W" || exit 8
for f in "$@"; do
 began=$(date '+%Y-%m-%d %H:%M:%S'); echo "== ${f[-70,-1]}"
 python3 -I "$D/FAST-LANDINGS-AND-TESTS/bounded.py" --memory=768 --minutes=${LOCK_MINUTES:-8} -- "$C" test "./$f" > "$W/.ts/${LOCK_LOG:-lock}.log" 2>&1; echo "exit $?"
 grep -aE '^\(fail|rror:| pass$| fail$|^\[bounded\]' "$W/.ts/${LOCK_LOG:-lock}.log" | cut -c1-240 | tail -12; sleep 2
 /usr/bin/log show --style compact --info --debug --start "$began" --predicate '(processID == 0 OR process == "sandboxd") AND eventMessage CONTAINS "deny" AND eventMessage CONTAINS "file-write"' 2>/dev/null | grep -oE 'Sandbox: .*' | sed -E 's/\([0-9]+\)//' | sort | uniq -c | cut -c1-240 | head -8
done
