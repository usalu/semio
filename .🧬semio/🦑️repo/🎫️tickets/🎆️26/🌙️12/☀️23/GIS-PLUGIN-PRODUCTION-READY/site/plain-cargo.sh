#!/bin/sh
# 🦀️ Plain Cargo in the frozen copy with the repository's release profile (~/.g/release.toml from profile.ts), because the capacity gate of `repo cargo` waits minutes per crate on a 16 GB machine. A guard pauses the compilers while less than 12 % of the memory is free. A number in ~/.g/cores overrides the job count. Usage: plain-cargo.sh <cargo arguments>
. "$(dirname "$0")/env.sh"
toolchain="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export PATH="$toolchain:$PATH" CARGO_HOME="${GIS_CARGO_HOME:-$live/.cache/b/r/m/cargo/home}" CARGO_TARGET_DIR="${GIS_TARGET:-$HOME/.g/target}" CARGO_BUILD_JOBS="${GIS_BUILD_CORES:-4}" SEMIO_BUILD_MODE=release RUSTUP_TOOLCHAIN=nightly-2026-07-20
unset RUSTC_WRAPPER
[ -z "$GIS_FIXED_CORES" ] && [ -f "$HOME/.g/cores" ] && CARGO_BUILD_JOBS="$(cat "$HOME/.g/cores")"
"$toolchain/cargo" "$@" &
cargo=$!
paused=
trap 'pkill -CONT -g 0 rustc; kill $cargo' INT TERM
while kill -0 $cargo 2>/dev/null; do
  free="$(memory_pressure -Q | awk '/free percentage/ {print int($NF)}')"
  if [ "${free:-50}" -lt 12 ] && [ -z "$paused" ]; then
    paused="$(pgrep -f "$CARGO_TARGET_DIR" | xargs -n1 -I{} sh -c 'ps -o comm= -p {} | grep -q rustc && echo {}' | tail -n +2)"
    [ -n "$paused" ] && { echo "[guard] $free % free, pausing: $paused"; kill -STOP $paused; }
  elif [ "${free:-0}" -gt 25 ] && [ -n "$paused" ]; then kill -CONT $paused 2>/dev/null; paused=; fi
  sleep 3
done
[ -n "$paused" ] && kill -CONT $paused 2>/dev/null
wait $cargo
