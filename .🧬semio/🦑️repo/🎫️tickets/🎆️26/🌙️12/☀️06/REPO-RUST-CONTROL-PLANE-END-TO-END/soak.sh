#!/bin/bash
# Soak of the Rust daemon against a TS peer on scratch worktrees and a scratch store (never the real store). Usage: soak.sh <repo-binary> <scratch-dir>
set -u
REPO="$1"; S="$2"; HERE="$(cd "$(dirname "$0")" && pwd)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
ok() { printf 'PASS %s\n' "$1"; }; bad() { printf 'FAIL %s\n' "$1"; FAILED=1; }
FAILED=0
until_() { local n=$1; shift; for _ in $(seq 1 $((n*4))); do "$@" && return 0; sleep 0.25; done; return 1; }
rm -rf "$S"; mkdir -p "$S/store" "$S/ts" "$S/rs"
( cd "$HERE" && $BUN soak-ts-peer.ts seed "$S/ts" "$S/store" ts && $BUN soak-ts-peer.ts join "$S/rs" "$S/store" rs ) >/dev/null 2>&1
start_ts() { ( cd "$HERE" && nohup $BUN soak-ts-peer.ts run "$S/ts" "$S/store" ts > "$S/ts.log" 2>&1 & echo $! > "$S/ts.pid" ); }
start_rs() { ( nohup "$REPO" replica run --worktree "$S/rs" --store "$S/store" --walk 5 --language en > "$S/rs.log" 2>&1 & echo $! > "$S/rs.pid" ); }
start_ts; start_rs; sleep 5
echo a > "$S/ts/a.txt"; ln -s a.txt "$S/ts/link"; mkdir -p "$S/ts/d"; echo deep > "$S/ts/d/e.txt"; echo b > "$S/rs/b.txt"; ln -s b.txt "$S/rs/rlink"
t() { [ "$(cat "$S/rs/a.txt" 2>/dev/null)" = a ] && [ "$(readlink "$S/rs/link")" = a.txt ] && [ "$(cat "$S/rs/d/e.txt" 2>/dev/null)" = deep ] && [ "$(cat "$S/ts/b.txt" 2>/dev/null)" = b ] && [ "$(readlink "$S/ts/rlink")" = b.txt ]; }
until_ 60 t && ok "files and symlinks converge both ways" || bad "files and symlinks converge both ways"
rm "$S/ts/a.txt" "$S/rs/rlink"
t2() { [ ! -e "$S/rs/a.txt" ] && [ ! -L "$S/ts/rlink" ]; }
until_ 60 t2 && ok "deletes converge both ways" || bad "deletes converge both ways"
kill -9 "$(cat "$S/rs.pid")"; echo while-dead > "$S/ts/dead.txt"; sleep 1; start_rs
t3() { [ "$(cat "$S/rs/dead.txt" 2>/dev/null)" = while-dead ]; }
until_ 60 t3 && ok "SIGKILL and restart: the edit made meanwhile arrives" || bad "SIGKILL and restart"
mkdir -p "$S/ts/bulk"; for i in $(seq 1 1100); do echo $i > "$S/ts/bulk/f$i.txt"; done
t4() { [ "$(ls "$S/rs/bulk" 2>/dev/null | wc -l | tr -d ' ')" = 1100 ]; }
until_ 120 t4 && ok "1100 files arrive on the Rust machine" || bad "1100 files arrive"
mv "$S/ts/bulk" "$S/ts-gone"
t5() { grep -q publish-paused "$S/ts/.cache/f/health.json" 2>/dev/null; }
until_ 60 t5 && ok "TS pauses its own mass delete" || bad "TS pauses its own mass delete"
sleep 3; [ "$(ls "$S/rs/bulk" | wc -l | tr -d ' ')" = 1100 ] && ok "no delete reached the Rust machine while paused" || bad "deletes leaked while paused"
printf '{"version":1,"wallMs":1,"scope":"publish","decision":"confirm","count":1100}' > "$S/ts/.cache/f/delete-breaker-confirm.json"
t6() { grep -q apply-quarantined "$S/rs/.cache/f/health.json" 2>/dev/null; }
until_ 90 t6 && ok "the Rust machine quarantines the inbound burst" || bad "inbound burst quarantined"
[ "$(ls "$S/rs/bulk" | wc -l | tr -d ' ')" -ge 100 ] && ok "quarantined deletes did not touch the files" || bad "quarantined deletes touched files"
( cd "$S/rs" && "$REPO" replica confirm --origin ts > "$S/confirm.log" 2>&1 ); echo "confirm exit=$?"
t7() { [ ! -d "$S/rs/bulk" ] || [ "$(ls "$S/rs/bulk" | wc -l | tr -d ' ')" = 0 ]; }
until_ 90 t7 && ok "after the operator confirms, the deletes arrive" || bad "deletes arrive after confirm"
mkdir -p "$S/rs/own"; for i in $(seq 1 1100); do echo $i > "$S/rs/own/f$i.txt"; done
t8() { [ "$(ls "$S/ts/own" 2>/dev/null | wc -l | tr -d ' ')" = 1100 ]; }
until_ 120 t8 && ok "1100 Rust files arrive on the TS machine" || bad "Rust files arrive"
mv "$S/rs/own" "$S/rs-gone"
t9() { grep -q publish-paused "$S/rs/.cache/f/health.json" 2>/dev/null; }
until_ 60 t9 && ok "Rust pauses its own mass delete" || bad "Rust pauses its own mass delete"
sleep 3; [ "$(ls "$S/ts/own" | wc -l | tr -d ' ')" = 1100 ] && ok "no delete reached the TS machine while paused" || bad "deletes leaked while paused (rust)"
kill -TERM "$(cat "$S/rs.pid")"; for _ in $(seq 1 40); do kill -0 "$(cat "$S/rs.pid")" 2>/dev/null || break; sleep 0.25; done
[ ! -e "$S/rs/.cache/f/daemon.lock" ] && ok "SIGTERM releases the lock" || bad "SIGTERM releases the lock"
kill -TERM "$(cat "$S/ts.pid")" 2>/dev/null
echo "soak failed=$FAILED"; exit $FAILED
