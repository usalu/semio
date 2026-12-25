#!/bin/bash
# 🦀️ Plain Cargo with the pinned toolchain and its own build folder, admitted by the host's capacity governor (`repo capacity run`): sh native-cargo.sh <cargo arguments>
# One build runs at a time, first come first served (NATIVE_FIRST=1 goes ahead of the waiting ones), with one job per 700 MB of its memory grant (at most NATIVE_JOBS, default 4; NATIVE_LINK_JOBS sets it outright for a lone link-time-optimised plugin, whose one compiler only shares its threads); a build the host's memory guard ends stays ended.
# `--hold <command>` waits here for the turn and then runs the command, whose own native-cargo.sh calls use that turn, also through a further `--hold`: a driver that waits inside the queue would be charged a capacity reservation all along. The driver runs under a small declared grant, without one it is booked at 1 GB. Every build asks for a grant of its own: a nested request above its parent's grant is refused as InvalidData.
[ -n "$NATIVE_CARGO_BASH" ] || NATIVE_CARGO_BASH=1 exec /bin/bash "$0" "$@"
unset NATIVE_CARGO_BASH
unset SEMIO_HOST_CAPACITY_GRANT SEMIO_HOST_CAPACITY_PLAN
cd /Users/ueli/Documents/semio || exit 1
[ -n "$NATIVE_FIRST" ] || { echo "Builds run centrally (central-tests.sh); read 🗑️generated/shared/round-<n>-*.txt instead of starting one." >&2; exit 75; }
C="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export PATH="$C:$PATH" RUSTC="$C/rustc" RUSTC_WRAPPER="${NATIVE_WRAPPER:-}" CARGO_BUILD_RUSTC="$C/rustc" CARGO_BUILD_RUSTC_WRAPPER="${NATIVE_WRAPPER:-}"
export CARGO_HOME="$PWD/.cache/native-mcp/home" CARGO_TARGET_DIR="$PWD/.cache/native-mcp/t" CARGO_BUILD_BUILD_DIR="$PWD/.cache/native-mcp/b" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 SEMIO_LANGUAGE=en
export SEMIO_TEST_ARTIFACT_DIR="${SEMIO_TEST_ARTIFACT_DIR:-$PWD/.cache/native-mcp/test-artifacts}"; mkdir -p "$SEMIO_TEST_ARTIFACT_DIR"
export SEMIO_PLUGIN_CATALOG="${SEMIO_PLUGIN_CATALOG:-${NATIVE_SOURCE:-$PWD/.cache/native-mcp/src}/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated}"
# While the shared store (NFS) is silent, every `repo capacity run` hangs in a file check without a time limit (blocker g1-m14-668). Then the command runs without it,
# but only when the governor's own status, which still answers, shows the memory as free; the memory guard keeps watching the build.
silent() { local store; store="$(sed -n 's/.*"storeRoot":"\([^"]*\)".*/\1/p' .cache/f/machine.json)"; [ -n "$store" ] && ! perl -e 'alarm 5; exec @ARGV' stat "$store" >/dev/null 2>&1; }
spare_now() { perl -e 'alarm 10; exec @ARGV' repo capacity status 2>/dev/null | sed -n 's/.*floor [0-9]* MB, \(-*[0-9]*\) MB spare.*/\1/p' | head -1; }
wait_spare() { local free; echo "native-cargo: the shared store is silent, running without repo capacity run once $1 MB are spare" >&2; while :; do free="$(spare_now)"; [ "${free:--1}" -ge "$1" ] && break; sleep 5; done; echo "native-cargo: $free MB spare, starting" >&2; }
hold=""
[ "$1" != --hold ] || { hold=1; shift; }
held=""; slot=$$
[ -z "$NATIVE_SLOT" ] || [ "$(cat "$PWD/.cache/native-mcp/running" 2>/dev/null)" != "$NATIVE_SLOT" ] || { held=1; slot="$NATIVE_SLOT"; }
args=()
while [ -z "$hold" ] && [ $# -gt 0 ]; do
  case "$1" in --jobs|-j) shift 2;; --jobs=*) shift;; *) args+=("$1"); shift;; esac
done
past=""; for arg in "${args[@]}"; do case "$past$arg" in --) past=1;; 1--target-dir*|1--config*|1--manifest-path*|1-p|1--package*) echo "error: $arg stands after --, so the test program gets it and not Cargo; put it before --" >&2; exit 2;; esac; done
case "${args[0]}" in check|test|build|run|clippy|rustc) args=("${args[0]}" --jobs "${NATIVE_JOBS:-2}" "${args[@]:1}");; esac
Q="$PWD/.cache/native-mcp/queue"; mkdir -p "$Q"
pid=""; ended=""
if [ -z "$held" ]; then
me="$([ -n "$NATIVE_FIRST" ] || echo 9)$(python3 -c 'import time;print(time.time_ns())').$$"; [ -z "$NATIVE_NEXT" ] || me="0.$NATIVE_NEXT.$$"
: > "$Q/$me"
trap 'ended=1; [ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -f "$Q/$me"; exit 143' INT TERM
trap 'rm -f "$Q/$me"; [ "$(cat "$Q/../running" 2>/dev/null)" = $$ ] && rm -f "$Q/../running"' EXIT
while :; do
  first=""
  for entry in $(ls "$Q" | sort -n); do
    if kill -0 "${entry##*.}" 2>/dev/null; then first="$entry"; break; else rm -f "$Q/$entry"; fi
  done
  if [ "$first" = "$me" ]; then
    holder="$(cat "$Q/../running" 2>/dev/null)"
    if [ -z "$holder" ] || ! kill -0 "$holder" 2>/dev/null; then
      rm -f "$Q/../running"; (set -C; echo $$ > "$Q/../running") 2>/dev/null && break
    fi
  fi
  sleep 3
done
fi
[ "$(df -m /System/Volumes/Data | awk 'END {print $4}')" -gt 17408 ] || python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/prune-builds.py" >&2
if [ -n "$hold" ]; then
  # NATIVE_HOLD_MEMORY: one grant for everything the driver builds, one build after the other, instead of a new wait for memory per build
  since="$(python3 -c 'import time;print(int(time.time()*1000))')"
  if silent; then
    wait_spare "${NATIVE_HOLD_MEMORY:-384}"
    env NATIVE_SLOT="$slot" NATIVE_GRANTED="${NATIVE_HOLD_MEMORY:-}" "$@" &
    pid=$!
    wait "$pid"; exit $?
  fi
  while :; do
    repo capacity run --memory="${NATIVE_HOLD_MEMORY:-384}" --cpu=1 --queued-since="$since" -- env -u SEMIO_HOST_CAPACITY_GRANT -u SEMIO_HOST_CAPACITY_PLAN NATIVE_SLOT="$slot" NATIVE_GRANTED="${NATIVE_HOLD_MEMORY:-}" sh -c 'touch "$0"; exec "$@"' "$Q/../started-$slot" "$@" &
    pid=$!
    wait "$pid"; code=$?
    # a driver that never started was refused for want of memory: keep the turn and ask again
    if [ -e "$Q/../started-$slot" ]; then rm -f "$Q/../started-$slot"; exit "$code"; fi
    [ -z "$ended" ] || exit "$code"
    echo "native-cargo: refused (code $code) before the start, asking again" >&2; sleep 15
  done
fi
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/keep-dependencies.py" >&2
[ -d "$CARGO_HOME/registry/cache" ] || { echo "error: the Cargo downloads are missing in .cache/native-mcp/home/registry" >&2; exit 74; }
# clones of one source share Cargo's units: drop those another tree compiled from other files (clone-units.py)
if [ -n "$NATIVE_SOURCE" ]; then
  units="$CARGO_BUILD_BUILD_DIR"; for arg in "${args[@]}"; do case "$arg" in *build.build-dir=*) units="${arg#*build.build-dir=}"; units="${units%\"}"; units="${units#\"}";; esac; done
  case "$units" in */b) units="$units/live";; esac
  [ ! -d "$units" ] || python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/clone-units.py" "$NATIVE_SOURCE" "$units" >&2 || exit 73
fi
if [ -n "$NATIVE_GRANTED" ] && [ -n "$held" ]; then
  jobs=$((NATIVE_GRANTED / 700)); [ "$jobs" -ge 1 ] || jobs=1
  for i in "${!args[@]}"; do [ "${args[$i]}" != --jobs ] || args[$((i + 1))]="$jobs"; done
  exec "$C/cargo" -Zunstable-options -C "${NATIVE_SOURCE:-$PWD/.cache/native-mcp/src}" "${args[@]}"
fi
since="$(python3 -c 'import time;print(int(time.time()*1000))')"
most="${NATIVE_MEMORY:-3072}"
while :; do
  # a heavy link of the model wave runs alone (native-models.mjs linkStep): wait, unless this run is part of its turn
  while [ -f "$PWD/.cache/native-mcp/heavy-link.lock" ] && read -r lockpid lockslot < "$PWD/.cache/native-mcp/heavy-link.lock" && kill -0 "$lockpid" 2>/dev/null && [ "$lockslot" != "$slot" ]; do
    echo "native-cargo: a heavy link runs alone, waiting" >&2; sleep 15
  done
  spare="$(repo capacity status 2>/dev/null | sed -n 's/.*floor [0-9]* MB, \(-*[0-9]*\) MB spare.*/\1/p' | head -1)"; spare="${spare:-0}"
  memory="$most"; [ "$spare" -ge "$most" ] || memory="$spare"; [ "$memory" -ge 1536 ] || memory=1536; [ "$memory" -le "$most" ] || memory="$most"
  [ -z "$NATIVE_RESERVE" ] || memory="$NATIVE_RESERVE"
  jobs=$((memory / 700)); [ "$jobs" -le "${NATIVE_JOBS:-4}" ] || jobs="${NATIVE_JOBS:-4}"; [ -z "$NATIVE_LINK_JOBS" ] || jobs="$NATIVE_LINK_JOBS"
  for i in "${!args[@]}"; do [ "${args[$i]}" != --jobs ] || args[$((i + 1))]="$jobs"; done
  if silent; then
    wait_spare 1536
    for i in "${!args[@]}"; do [ "${args[$i]}" != --jobs ] || args[$((i + 1))]=2; done
    "$C/cargo" -Zunstable-options -C "${NATIVE_SOURCE:-$PWD/.cache/native-mcp/src}" "${args[@]}"; exit $?
  fi
  repo capacity run --memory="$memory" --cpu="$jobs" --queued-since="$since" -- "$C/cargo" -Zunstable-options -C "${NATIVE_SOURCE:-$PWD/.cache/native-mcp/src}" "${args[@]}" &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    free=$(df -m /System/Volumes/Data | awk 'END {print $4}')
    if [ "$free" -lt 6144 ]; then echo "error: stopped, only $free MB of disk space left" >&2; ended=1; kill "$pid"; fi
    sleep 1
  done
  wait "$pid"; code=$?
  [ -z "$ended" ] && { [ "$code" -eq 75 ] || [ "$code" -eq 2 ]; } || break
  repo capacity run --memory=64 --cpu=1 -- true >/dev/null 2>&1 || broken=$((${broken:-0} + 1))
  [ "${broken:-0}" -lt 5 ] || { echo "error: repo capacity run itself fails five times (see the lines above), this is no lack of memory" >&2; break; }
  echo "native-cargo: no capacity yet, keeping the place in the line" >&2; sleep 5
done
exit "$code"
