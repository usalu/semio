#!/bin/bash
# Self-update proof of the Rust daemon on a scratch worktree and a scratch store. Usage: self-update.sh <repo-binary> <scratch-dir>
set -u
REPO="$1"; S="$2"; HERE="$(cd "$(dirname "$0")" && pwd)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
ok() { printf 'PASS %s\n' "$1"; }; bad() { printf 'FAIL %s\n' "$1"; FAILED=1; }
FAILED=0
until_() { local n=$1; shift; for _ in $(seq 1 $((n*4))); do "$@" && return 0; sleep 0.25; done; return 1; }
rm -rf "$S"; mkdir -p "$S/store" "$S/rs" "$S/entry/native" "$S/ts"
( cd "$HERE" && $BUN soak-ts-peer.ts seed "$S/ts" "$S/store" ts && $BUN soak-ts-peer.ts join "$S/rs" "$S/store" rs ) >/dev/null 2>&1
CODE="$S/rs/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🟦️.ts"
mkdir -p "$(dirname "$CODE")"; echo 'export const version = 1;' > "$CODE"
cp "$REPO" "$S/entry/native/repo"; chmod +x "$S/entry/native/repo"
cp "$REPO" "$S/newer"; chmod +x "$S/newer"
printf '{"command":["cp","%s","%s/built"],"output":"built"}' "$S/newer" "$S/rs" > "$S/entry/native/build.json"
echo engine > /dev/null; printf rust > "$S/entry/engine"
start() { ( SEMIO_FLEET_ENTRY_DIR="$S/entry" SEMIO_FLEET_RESTART_STABLE_MS=1000 SEMIO_FLEET_RESTART_DEFER_MS=2000 nohup sh -c '"$0" replica run --worktree "$1" --store "$2" --walk 5 --language en > "$3" 2>&1; echo $? > "$4"' "$S/entry/native/repo" "$S/rs" "$S/store" "$S/rs$1.log" "$S/exit$1" > /dev/null 2>&1 & echo $! > "$S/rs.pid" ); }
digest() { cat "$S/entry/native/repo.digest" 2>/dev/null; }
start 1; sleep 8
echo 'export const version = 2;' > "$CODE"
d1=""; t1() { d1=$(digest); [ -n "$d1" ]; }
until_ 240 t1 && ok "the admitted new code is built and staged: $d1" || bad "new code staged"
dead() { ! kill -0 "$(cat "$S/rs.pid")" 2>/dev/null; }
until_ 120 dead && ok "the daemon stopped to restart into the staged binary" || bad "daemon restarted itself"
[ "$(cat "$S/exit1" 2>/dev/null)" = 75 ] && ok "the daemon exited with 75 (restart into the new binary)" || bad "exit code 75: $(cat "$S/exit1" 2>/dev/null)"
start 2; sleep 8
echo 'export const version = 3;' > "$CODE"
t2() { [ -n "$(digest)" ] && [ "$(digest)" != "$d1" ]; }
until_ 240 t2 && ok "the next code gets its binary staged: $(digest)" || bad "third code staged"
kill -TERM "$(cat "$S/rs.pid")" 2>/dev/null
echo "self-update failed=$FAILED"; exit $FAILED
