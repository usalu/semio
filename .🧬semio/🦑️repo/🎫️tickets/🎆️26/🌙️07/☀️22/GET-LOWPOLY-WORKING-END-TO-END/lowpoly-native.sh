#!/bin/zsh
# 🦀️ The one native Cargo lane of the lowpoly work. It builds from a frozen copy of the sources (~/.lp/src), so edits of other machines to the framework cannot break a run; only the paths in frozen-sync.txt follow the live tree, and only at a full check.
# One lowpoly compiler at a time (🗑️generated/queue holds the waiting runs: wasm* first, then check-full, then the others in order of arrival), under the host-wide guard shared with the XLSX work (at most two compilers on the host, disk and memory floors).
# check-full copies those paths from live and, when it compiles, keeps them as the last good state. wasm* builds the live state, or with GOOD=1 the last good one. Every other run uses the copy as the last full check left it; SYNC=1 copies from live first.
# Usage: lowpoly-native.sh <name> <artifact|hub|root|repo-relative folder of a Cargo workspace> <cargo verb> <args...>   Env: SYNC=1, GOOD=1, JOBS=3, SLOTS=2, MIN_DISK_GIB=16, ABORT_DISK_GIB=12, GRANT_MB=1280 (memory grant; the memory warden cancels Cargo without one)   Log: 🗑️generated/<name>.log, status: 🗑️generated/lane.txt
set -u
here=${0:A:h}; live=${here%%/.🧬semio/*}; out="$here/🗑️generated"; root=$HOME/.lp/src; good=$HOME/.lp/good; lock="$live/.cache/b/tmp/lowpoly-native/lane.lock"; mkdir -p "$out" "${lock:h}"
workspace_of() {
  case $1 in
    artifact) work="$root/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly" ;;
    hub) work="$root/🌎️hub" ;;
    root) work="$root" ;;
    *) work="$root/$1" ;;
  esac
}
refuse() { echo "$1 EXIT 2 $(date +%T) $2" >> "$out/lane.txt"; echo "$2" >&2; exit 2; }
tools=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
if [ -z "${LOWPOLY_LANE:-}" ]; then
  workspace_of "$2"; [ -f "$work/Cargo.toml" ] || refuse "$1" "no Cargo workspace at $2"
  members=$(cd "$work" && env CARGO_HOME="$live/.cache/b/tmp/lowpoly-cargo-home" CARGO_BUILD_RUSTC=$tools/rustc CARGO_BUILD_RUSTC_WRAPPER= $tools/cargo metadata --no-deps --offline --format-version 1 2>/dev/null)
  previous=""
  for word in "$@"; do
    if [ "$previous" = -p ] && [ "$3" = test ] && [ -n "$members" ] && [[ "$members" != *"\"name\":\"$word\""* ]]; then refuse "$1" "$word is no member of the workspace $2: use the folder its Cargo.toml names under workspace"; fi
    previous=$word
  done
  echo "$1 QUEUED $(date +%T)" >> "$out/lane.txt"
  case $1 in (wasm*) rank=0 ;; (check-full) rank=1 ;; (*) rank=2 ;; esac
  queue="$out/queue"; mkdir -p "$queue"; turn="$queue/$rank-$(date +%s)-$$"; echo "$1" > "$turn"
  trap 'rm -f "$turn"; exit 143' TERM INT HUP
  while :; do
    first=""
    for entry in "$queue"/*(N); do if kill -0 ${entry##*-} 2>/dev/null; then first=$entry; break; else rm -f "$entry"; fi; done
    if [ "$first" = "$turn" ]; then
      LOWPOLY_LANE=1 LOWPOLY_TURN=$turn /usr/bin/lockf -k -t 5 "$lock" zsh "$0" "$@" & lane=$!
      trap 'kill -TERM $lane 2>/dev/null; rm -f "$turn"; exit 143' TERM INT HUP
      wait $lane; code=$?
      if [ $code -eq 75 ] && [ -f "$turn" ]; then continue; fi
      rm -f "$turn"; exit $code
    fi
    sleep 3
  done
fi
mirror() {
  local item
  while IFS= read -r item; do
    [ -d "$1/$item" ] || continue
    mkdir -p "$2/$item"; /usr/bin/rsync -a --delete --exclude node_modules --exclude target --exclude '*.ts' --exclude '*.tsx' "$1/$item/" "$2/$item/" || return 1
  done < "$here/frozen-sync.txt"
}
rm -f "${LOWPOLY_TURN:-}"
[ ${GRANT_MB:-1280} -ge 1280 ] || GRANT_MB=1280
name=$1; place=$2; verb=$3; shift 3
xlsx="$live/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END"
echo "$name START $(date +%T)" >> "$out/lane.txt"
for marker in 📋️build-owners.json 📋️project.json; do [ -f "$root/$marker" ] || cp -c "$live/$marker" "$root/"; done
case $name in
  check-full) mirror "$live" "$root" ;;
  wasm*) if [ -n "${GOOD:-}" ] && [ -f "$good/ready" ]; then mirror "$good" "$root"; else mirror "$live" "$root"; fi ;;
  *) [ -n "${SYNC:-}" ] && mirror "$live" "$root" ;;
esac
[ -d "$HOME/.lp/overlay" ] && /usr/bin/rsync -a "$HOME/.lp/overlay/" "$root/"
python3 "$here/lowpoly-adapt.py" || refuse "$name" "adapting the frozen copy failed"
workspace_of "$place"
if [ ! -f "$work/Cargo.toml" ]; then echo "$name EXIT 2 $(date +%T) no Cargo workspace at $place" >> "$out/lane.txt"; exit 2; fi
own=$live/.cache/b/tmp/lowpoly-frozen
export PATH="$tools:$PATH" CARGO_HOME=$live/.cache/b/tmp/lowpoly-cargo-home CARGO_BUILD_RUSTC=$tools/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$own/target CARGO_BUILD_BUILD_DIR=$own/build SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT=$live SEMIO_BUILD_MODE=prototype
cd "$live" || exit 2
SLOTS=${SLOTS:-2} MIN_DISK_GIB=${MIN_DISK_GIB:-16} MIN_MEM_PCT=30 ABORT_DISK_GIB=${ABORT_DISK_GIB:-12} zsh "$xlsx/resource-guard.sh" zsh "$here/lane-run.sh" "$xlsx/granted.sh" ${GRANT_MB:-1280} "$root" "$work" $tools/cargo $verb ${JOBS:-3} "$@" > "$out/$name.log" 2>&1
code=$?
if [ $name = check-full ] && ! grep -qE 'could not compile .*\((lib|bin)\)' "$out/$name.log" && grep -qE 'Finished|could not compile .*test' "$out/$name.log"; then mirror "$root" "$good" && touch "$good/ready" && echo "check-full GOOD $(date +%T)" >> "$out/lane.txt"; fi
if [[ $name = wasm* ]] && [ $code -eq 0 ]; then mirror "$root" "$good" && touch "$good/ready"; fi
echo "$name EXIT $code $(date +%T)" >> "$out/lane.txt"
exit $code
