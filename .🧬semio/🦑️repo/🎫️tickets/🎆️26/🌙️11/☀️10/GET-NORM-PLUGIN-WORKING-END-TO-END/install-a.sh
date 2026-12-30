#!/bin/sh
# Installs group A on the coordinator's word only: keeps the old binary, applies the patches to live, builds the release binary, probes that it opens the compiler partition, and only then activates it
# through `repo run repo-mcp:install`, compiling on this machine only. A binary that fails the probe is never installed and the patches are undone. `sh install-a.sh --back` puts the kept binary back.
# Refuses while cargo test/build runs or with less than 18 GiB free; ends its own install when less than 8 GiB stay free. `sh install-a.sh --go` asks nothing and prints what it does; without `--go` it refuses.
cd "$(dirname "$0")" && T=$PWD && cd "${SEMIO_INSTALL_ROOT:-/Users/ueli/Documents/semio}" || exit 1
case "$*" in --go|--back) ;; *) echo "REFUSED this installs group A into live: it runs only as 'sh install-a.sh --go', or '--back' to return to the kept binary"; exit 1 ;; esac
BUN=$(echo "$HOME"/Library/Caches/semio/runtimes/bun/90987a*/bun)
S=$HOME/.local/share/semio/repo; L=$HOME/build-pause; B=$L/binary-before-a
free() { df -g /System/Volumes/Data | awk 'END { print $4 }'; }
# A repo call of any session that meets a patched contract it does not read starts its own install unless one holds the flight lock or ran in the last 900 s.
# The row below is that "ran just now", so no call can start one between the patches and our lock; our own explicit install ignores it.
hold() {
  /usr/bin/python3 -I -c 'import fcntl,sys; fcntl.flock(open(sys.argv[1],"a"), fcntl.LOCK_EX|fcntl.LOCK_NB)' "$1/reinstall.lock" 2>/dev/null || return 1
  printf '{"atMs":%s000,"ok":true,"output":"","snapshot":"held-by-install-a"}' "$(date +%s)" > "$1/reinstall-last.json.install-a" && mv "$1/reinstall-last.json.install-a" "$1/reinstall-last.json"
}
# The kept generation, the two pointers and the dispatcher go back where they were; needs nothing of the new binary.
back() {
  GEN=$(ls "$B/g") && mkdir -p "$S/g" && { [ -d "$S/g/$GEN" ] || cp -cRp "$B/g/$GEN" "$S/g/"; } && cp -p "$B/current.json" "$B/dispatch-native.json" "$S/" && cp -p "$B/repo-dispatcher" "$HOME/.local/bin/repo" &&
    echo "$(date +%T) old binary is active again (generation $GEN)"
}
# 0 when the binary $1 reads the compiler partition: exit 0 and the one capacity answer. Read only; 75 means the probe did not run and is asked again.
probe() {
  for TRY in 1 2 3 4 5 6; do
    OUT=$(env -i HOME="$HOME" PATH=/usr/bin:/bin:/usr/sbin:/sbin SEMIO_TOOL_REPO="$1" "$1" --observe-compiler-capacity-history-v1 'semio_s_artifact_process_process3d_editor|host|library' 2>"$L/probe-a.err"); CODE=$?
    [ "$CODE" -eq 75 ] || break
    sleep "${SEMIO_PROBE_PAUSE:-20}"
  done
  echo "$(date +%T) probe of $1: exit $CODE, answer $OUT"
  [ "$CODE" -eq 0 ] && printf '%s\n' "$OUT" | grep -qxE '\{"peakMegabytes":(null|[0-9]+),"version":1\}'
}
[ "$*" != --back ] || { [ -d "$B/g" ] || { echo "REFUSED no kept binary in $B"; exit 1; }; back; exit; }
pgrep -f 'bin/cargo (test|build|check)' >/dev/null && { echo "REFUSED a cargo run is alive"; exit 1; }
[ "$(free)" -ge 18 ] || { echo "REFUSED $(free) GiB free, 18 needed"; exit 1; }
[ -e "$B" ] && { echo "REFUSED $B exists: an earlier backup is not overwritten"; exit 1; }
mkdir -p "$L"
loads() { SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off repo cargo --store=shared --configuration=release --parallelism=1 --language=en -- metadata --offline --format-version 1 --manifest-path "$PWD/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml" --locked >/dev/null 2>"$L/metadata-a.err"; }
loads || { echo "REFUSED live does not load: a manifest is missing or broken, or Cargo.lock does not fit; $L/metadata-a.err"; exit 1; }
GEN=$(/usr/bin/python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["generation"])' "$S/current.json") || exit 1
mkdir -p "$B/g" && cp -cRp "$S/g/$GEN" "$B/g/" && cp -p "$S/current.json" "$S/dispatch-native.json" "$B/" && cp -p "$HOME/.local/bin/repo" "$B/repo-dispatcher" || { echo "REFUSED backup failed"; exit 1; }
echo "$(date +%T) old binary kept in $B (generation $GEN)"
hold "$S" || { echo "REFUSED another repo install holds $S/reinstall.lock"; exit 1; }
"$BUN" "$T/build-pause.ts" --go --group=a --skip=native-repo > "$L/patches-a.log" 2>&1; CODE=$?; cat "$L/patches-a.log"
RUN=$(sed -n 's/^APPLY to the live tree; run folder \(.*\); [0-9]* build processes running$/\1/p' "$L/patches-a.log" | head -1)
[ "$CODE" -eq 0 ] || { echo "STOP patches"; exit 1; }
undo() { "$BUN" "$T/build-pause.ts" --undo=all --run="$RUN"; }
loads || { echo "STOP nothing installed, live does not load: a manifest is missing or broken, or Cargo.lock does not fit; $L/metadata-a.err; undo the patches: build-pause.ts --undo=all"; exit 1; }
# Runs one repo target with its log, ends it when the disk runs low and renews the hold, so that no other session starts an install of the patched tree meanwhile.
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
echo "$(date +%T) build; log $L/build-a.log"
watched repo-mcp:build:release "$L/build-a.log" || { echo "STOP nothing installed, the build failed; undoing the patches"; undo; exit 1; }
probe "$NEW" || { echo "STOP nothing installed, the new binary does not read the compiler partition ($L/probe-a.err); undoing the patches"; undo; exit 1; }
echo "$(date +%T) install; log $L/install-a.log"
watched repo-mcp:install "$L/install-a.log"; CODE=$?
ACTIVE=$(/usr/bin/python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["generation"])' "$S/current.json")
echo "$(date +%T) install exit $CODE; active $ACTIVE"
probe "$S/g/$ACTIVE/repo" || { echo "STOP the active binary does not read the compiler partition"; back; exit 1; }
# Last step: the workaround that paused the content collection (contents/collected.json dated 2100) ends once the new collector is installed: the marker is redated to 0, so the next promotion collects.
M="$PWD/.🧬semio/🦑️repo/⚡️cache/implementation/contents/collected.json"
if [ "$CODE" -eq 0 ] && grep -qF '"atMs":4102444800000' "$M" 2>/dev/null; then printf '{"atMs":0}' > "$M" && echo "$(date +%T) content collection runs again: the 2100 marker is redated"; fi
exit $CODE
