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
hold=""
[ "$1" != --hold ] || { hold=1; shift; }
held=""; slot=$$
[ -z "$NATIVE_SLOT" ] || [ "$(cat "$PWD/.cache/native-mcp/running" 2>/dev/null)" != "$NATIVE_SLOT" ] || { held=1; slot="$NATIVE_SLOT"; }
args=()
while [ -z "$hold" ] && [ $# -gt 0 ]; do
  case "$1" in --jobs|-j) shift 2;; --jobs=*) shift;; *) args+=("$1"); shift;; esac
done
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
  repo capacity run --memory=384 --cpu=1 -- env -u SEMIO_HOST_CAPACITY_GRANT -u SEMIO_HOST_CAPACITY_PLAN NATIVE_SLOT="$slot" "$@" &
  pid=$!
  wait "$pid"; exit $?
fi
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/keep-dependencies.py" >&2
[ -d "$CARGO_HOME/registry/cache" ] || { echo "error: the Cargo downloads are missing in .cache/native-mcp/home/registry" >&2; exit 74; }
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
