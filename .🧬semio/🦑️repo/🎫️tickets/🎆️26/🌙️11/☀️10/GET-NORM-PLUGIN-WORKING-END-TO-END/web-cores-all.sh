#!/bin/sh
# 🌐️ web-cores-all.sh <component…>: builds several norm web cores in ONE cargo run, so that cargo spreads the work over all cores; publishes each core to ~/norms-web-cores as soon as it is linked. Settings, folders and the check before the start as in web-core-native.sh.
# 🧵️ JOBS (6), of these LINK_JOBS (2) components at a time. 💽️ Ends below DISK_FLOOR (15000) MB of free disk; a repeat goes on where it ended. Run it as `sh booked.sh 5000 4 sh web-cores-all.sh …` so that the memory guard knows it.
# @see ./web-core-native.sh
set -u
tc="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"; out="$HOME/norms-web-cores"; mkdir -p "$out"
export PATH="$tc:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin" RUSTC="$tc/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$tc/rustc" CARGO_BUILD_RUSTC_WRAPPER= CARGO_NET_OFFLINE=true CARGO_BUILD_BUILD_DIR="$out/build"
export CARGO_HOME="${NORM_CARGO_HOME:-/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home}"
export SEMIO_BUILD_MODE=release CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_STRIP=symbols CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_INCREMENTAL=false
# 🔎️ A frozen tree with a doubled module, an unparsable Cargo.toml or an unresolved app-surface name starts no core.
sh "$(cd "$(dirname "$0")" && pwd)/norm-sync-all.sh" --check || exit 2
cd "$HOME/norm-frozen/🌎️hub" || exit 2; rel="$out/target/wasm32-wasip2/release"; began=$(date +%s); mark=$(mktemp "$out/.began.XXXXXX")
packages=; for name in "$@"; do packages="$packages -p semio-hub-$name-component"; done
publish() { for name in $all; do
    file="semio_hub_$(echo "$name" | tr - _)_component.wasm"; [ -f "$rel/$file" ] && [ "$rel/$file" -nt "$mark" ] && [ ! "$out/$file" -nt "$rel/$file" ] || continue
    [ $(($(date +%s) - $(stat -f %m "$rel/$file"))) -ge 8 ] || continue
    cp "$rel/$file" "$out/$file.new" && mv "$out/$file.new" "$out/$file"
    printf '{"component":"%s","bytes":%s,"sha256":"%s","seconds":%s}\n' "$name" "$(stat -f %z "$out/$file")" "$(shasum -a 256 "$out/$file" | cut -d' ' -f1)" "$(($(date +%s) - began))" | tee "$out/$name.json"
  done; }
all="$*"; echo "[native] $all: start $(date +%T)"
# 🚦️ One cargo run (a second selection of packages would switch other features on and build everything twice). A component needs up to 3 GB at its end and the memory guard ends cargo at 9.8 GB: of the running component compilers only LINK_JOBS (2) go on, the others are paused until one has ended.
links() { ps axo pid=,command= | grep -E 'bin/rustc --crate-name semio_hub_norm[a-z_]*_component ' | grep -v grep | awk '{print $1}' | sort -n; }
turn() { n=0; for l in $(links); do n=$((n+1)); if [ "$n" -le "${LINK_JOBS:-2}" ]; then kill -CONT "$l" 2>/dev/null; else kill -STOP "$l" 2>/dev/null; fi; done; }
# shellcheck disable=SC2086
"$tc/cargo" build -j "${JOBS:-6}" $packages --keep-going --lib --release --target wasm32-wasip2 --locked --offline --target-dir "$out/target" & pid=$!
trap 'for l in $(links); do kill -CONT "$l"; done; kill -TERM "$pid" 2>/dev/null; rm -f "$mark"; exit 143' INT TERM
while kill -0 "$pid" 2>/dev/null; do sleep 3; turn; publish; [ "$(df -m "$HOME" | awk 'END{print $4}')" -ge "${DISK_FLOOR:-15000}" ] || { echo "[native] disk below ${DISK_FLOOR:-15000} MB, ending"; for l in $(links); do kill -CONT "$l"; done; kill -TERM "$pid"; }; done
wait "$pid"; code=$?; sleep 8; publish; rm -f "$mark"; echo "[native] exit $code after $(($(date +%s) - began)) s"; exit "$code"
