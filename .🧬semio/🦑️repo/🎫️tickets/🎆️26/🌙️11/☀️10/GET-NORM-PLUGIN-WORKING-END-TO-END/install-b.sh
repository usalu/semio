#!/bin/sh
# 📦️ Installs the repo tool part of the second batch (group c2 of build-pause.ts) on the coordinator's word only, in the window between the small and the large norm runs:
# keeps the old binary, checks the broker protocol, applies the patches to live, runs their tests, builds the release binary, probes that it opens the compiler partition and only then installs it
# through `repo run repo-mcp:install`, compiling on this machine only. Any failure before the install undoes the patches.
# `sh install-b.sh --go` asks nothing and prints what it does; `--back` puts the kept binary and the unpatched sources back; without either it refuses.
cd "$(dirname "$0")" && T=$PWD && cd "${SEMIO_INSTALL_ROOT:-/Users/ueli/Documents/semio}" || exit 1
case "$*" in --go|--back) ;; *) echo "REFUSED this installs the second batch into live: it runs only as 'sh install-b.sh --go', or '--back' to return"; exit 1 ;; esac
BUN=$(echo "$HOME"/Library/Caches/semio/runtimes/bun/90987a*/bun)
S=$HOME/.local/share/semio/repo; L=$HOME/build-pause; B=$L/binary-before-b
A="$PWD/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission"
EXPECTED=437500c3daf4
free() { df -g /System/Volumes/Data | awk 'END { print $4 }'; }
# Holds every other session's automatic reinstall off while the tree is patched (see install-a.sh).
hold() {
  /usr/bin/python3 -I -c 'import fcntl,sys; fcntl.flock(open(sys.argv[1],"a"), fcntl.LOCK_EX|fcntl.LOCK_NB)' "$1/reinstall.lock" 2>/dev/null || return 1
  printf '{"atMs":%s000,"ok":true,"output":"","snapshot":"held-by-install-b"}' "$(date +%s)" > "$1/reinstall-last.json.install-b" && mv "$1/reinstall-last.json.install-b" "$1/reinstall-last.json"
}
binary_back() {
  GEN=$(ls "$B/g") && mkdir -p "$S/g" && { [ -d "$S/g/$GEN" ] || cp -cRp "$B/g/$GEN" "$S/g/"; } && cp -p "$B/current.json" "$B/dispatch-native.json" "$S/" && cp -p "$B/repo-dispatcher" "$HOME/.local/bin/repo" &&
    echo "$(date +%T) old binary is active again (generation $GEN)"
}
undo() { "$BUN" "$T/build-pause.ts" --undo=all --run="$RUN"; }
# The computed digest of the admission schema and the one the scheduler manifest declares, as "<computed> <declared>".
protocol() {
  "$BUN" -e 'const m = await import(process.argv[1]); const text = require("node:fs").readFileSync(process.argv[2], "utf8"); console.log(m.admissionProtocolDigestV1().slice(0, 12), m.admissionProtocolOfManifestV1(text)?.slice(0, 12))' "$A/🔏️protocol/🟦️.ts" "$A/📦️packages/🦀️rust/Cargo.toml"
}
probe() {
  for TRY in 1 2 3 4 5 6; do
    OUT=$(env -i HOME="$HOME" PATH=/usr/bin:/bin:/usr/sbin:/sbin SEMIO_TOOL_REPO="$1" "$1" --observe-compiler-capacity-history-v1 'semio_s_artifact_process_process3d_editor|host|library' 2>"$L/probe-b.err"); CODE=$?
    [ "$CODE" -eq 75 ] || break
    sleep "${SEMIO_PROBE_PAUSE:-20}"
  done
  echo "$(date +%T) probe of $1: exit $CODE, answer $OUT"
  [ "$CODE" -eq 0 ] && printf '%s\n' "$OUT" | grep -qxE '\{"peakMegabytes":(null|[0-9]+),"version":1\}'
}
if [ "$*" = --back ]; then
  [ -d "$B/g" ] || { echo "REFUSED no kept binary in $B"; exit 1; }
  binary_back || exit 1
  RUN=$(cat "$L/run-b") && undo || { echo "STOP the old binary is active, the patches of $L/run-b are not undone"; exit 1; }
  echo "$(date +%T) sources restored; the next command with SEMIO_REPO_SEAL=promote seals them"
  SEMIO_REPO_SEAL=promote repo --language=en capacity status >/dev/null 2>"$L/promote-b.err" || echo "the promotion did not run: $L/promote-b.err"
  exit 0
fi
pgrep -f 'bin/cargo (test|build|check)' >/dev/null && { echo "REFUSED a cargo run is alive"; exit 1; }
[ "$(free)" -ge 18 ] || { echo "REFUSED $(free) GiB free, 18 needed"; exit 1; }
[ -e "$B" ] && { echo "REFUSED $B exists: an earlier backup is not overwritten"; exit 1; }
[ "$(protocol)" = "$EXPECTED $EXPECTED" ] || { echo "REFUSED the broker protocol of live is $(protocol), $EXPECTED expected"; exit 1; }
mkdir -p "$L"
loads() { SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off repo cargo --store=shared --configuration=release --parallelism=1 --language=en -- metadata --offline --format-version 1 --manifest-path "$PWD/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml" --locked >/dev/null 2>"$L/metadata-b.err"; }
loads || { echo "REFUSED live does not load: $L/metadata-b.err"; exit 1; }
GEN=$(/usr/bin/python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["generation"])' "$S/current.json") || exit 1
mkdir -p "$B/g" && cp -cRp "$S/g/$GEN" "$B/g/" && cp -p "$S/current.json" "$S/dispatch-native.json" "$B/" && cp -p "$HOME/.local/bin/repo" "$B/repo-dispatcher" || { echo "REFUSED backup failed"; exit 1; }
echo "$(date +%T) old binary kept in $B (generation $GEN)"
hold "$S" || { echo "REFUSED another repo install holds $S/reinstall.lock"; exit 1; }
"$BUN" "$T/build-pause.ts" --go --group=c2 > "$L/patches-b.log" 2>&1; CODE=$?; cat "$L/patches-b.log"
RUN=$(sed -n 's/^APPLY to the live tree; run folder \(.*\); [0-9]* build processes running$/\1/p' "$L/patches-b.log" | head -1)
[ -n "$RUN" ] && printf '%s\n' "$RUN" > "$L/run-b"
[ "$CODE" -eq 0 ] || { echo "STOP patches; look at $L/patches-b.log before anything else"; exit 1; }
[ "$(protocol)" = "$EXPECTED $EXPECTED" ] || { echo "STOP the patched tree speaks $(protocol), not $EXPECTED; undoing the patches"; undo; exit 1; }
loads || { echo "STOP live does not load after the patches ($L/metadata-b.err); undoing them"; undo; exit 1; }
: > "$L/tests-b.log"
# Left out: the stranded, attach and reclaim suites, which hold failures without these patches.
for TEST in \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🏚️stranded/🧪️tests/remount.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🧟️zombie/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🫂️holders/🧪️tests/pressed.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🫂️holders/🧪️tests/value.test.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🫂️holders/🧪️tests/🟦️.ts" \
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🚦️guard/🧪️tests/📉️adjusted-figure.test.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🧪️tests/🧱️stand-in.test.ts" \
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🔪️call-signal.test.ts"; do
  one() { SEMIO_WORKSPACE_ROOT="$PWD" repo --language=en capacity run --memory=600 -- "$BUN" test "./$TEST" >> "$L/tests-b.log" 2>&1; }
  one || one || { echo "STOP test failed: $TEST ($L/tests-b.log); undoing the patches"; undo; exit 1; }
  echo "$(date +%T) passed $TEST"
done
watched() {
  SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off repo run "$1" > "$2" 2>&1 &
  PID=$!
  tail -f "$2" &
  TAIL=$!
  while kill -0 "$PID" 2>/dev/null; do
    [ "$(free)" -lt 8 ] && { echo "STOP $(free) GiB free: ending $1"; kill -TERM "$PID"; break; }
    hold "$S"
    sleep "${SEMIO_PROBE_PAUSE:-10}"
  done
  wait "$PID"; DONE=$?
  kill "$TAIL"
  return "$DONE"
}
NEW="$PWD/.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo"
echo "$(date +%T) build; log $L/build-b.log"
watched repo-mcp:build:release "$L/build-b.log" || { echo "STOP nothing installed, the build failed; undoing the patches"; undo; exit 1; }
probe "$NEW" || { echo "STOP nothing installed, the new binary does not read the compiler partition ($L/probe-b.err); undoing the patches"; undo; exit 1; }
echo "$(date +%T) install; log $L/install-b.log"
watched repo-mcp:install "$L/install-b.log"; CODE=$?
ACTIVE=$(/usr/bin/python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["generation"])' "$S/current.json")
echo "$(date +%T) install exit $CODE; active $ACTIVE"
probe "$S/g/$ACTIVE/repo" || { echo "STOP the active binary does not read the compiler partition"; binary_back; undo; exit 1; }
echo "way back: sh install-b.sh --back"
exit $CODE
