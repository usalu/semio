#!/bin/sh
# 🛟️ web-core-native.sh <component…>: links norm web cores with plain cargo and rustc while the shared store is away and every `repo` call hangs (24 December, 09:12). Same settings as web-core.sh; target folder ~/norms-web-cores/target, sources from ~/norm-frozen only.
# 💽️ Ends below 15,000 MB of free disk. JOBS (3).
# @see ./web-core.sh
set -u
tc="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"; out="$HOME/norms-web-cores"; mkdir -p "$out"
export PATH="$tc:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin" RUSTC="$tc/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$tc/rustc" CARGO_BUILD_RUSTC_WRAPPER= CARGO_NET_OFFLINE=true CARGO_BUILD_BUILD_DIR="$out/build"
export CARGO_HOME="/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home"
export SEMIO_BUILD_MODE=release CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_STRIP=symbols CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_INCREMENTAL=false
# 🔎️ A frozen tree with a doubled module, an unparsable Cargo.toml or an unresolved app-surface name starts no core.
sh "$(cd "$(dirname "$0")" && pwd)/norm-sync-all.sh" --check || exit 2
cd "$HOME/norm-frozen/🌎️hub" || exit 2; failed=0
for name in "$@"; do
  file="semio_hub_$(echo "$name" | tr - _)_component.wasm"; began=$(date +%s); echo "[native] $name: start $(date +%T)"
  /usr/bin/time -l nice -n 5 "$tc/cargo" rustc -j "${JOBS:-3}" -p "semio-hub-$name-component" --lib --release --target wasm32-wasip2 --locked --offline --crate-type cdylib --target-dir "$out/target" &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do sleep 5; [ "$(df -m "$HOME" | awk 'END{print $4}')" -ge 15000 ] || { echo "[native] disk below 15,000 MB, ending"; pkill -TERM -P "$pid"; }; done
  wait "$pid"; code=$?; core=$(find "$out/target/wasm32-wasip2/release" -maxdepth 2 -name "$file" 2>/dev/null | head -1)
  if [ "$code" -eq 0 ] && [ -n "$core" ]; then cp -c "$core" "$out/$file"; printf '{"component":"%s","bytes":%s,"sha256":"%s","seconds":%s}\n' "$name" "$(stat -f %z "$out/$file")" "$(shasum -a 256 "$out/$file" | cut -d' ' -f1)" "$(($(date +%s) - began))" | tee "$out/$name.json"; else failed=1; fi
  echo "[native] $name: exit $code after $(($(date +%s) - began)) s"
done
exit "$failed"
