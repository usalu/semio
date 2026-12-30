#!/bin/sh
# 🌐️ web-core.sh <component…>: links the release core of norm components (norm, norm-energy, norm-eurocode, norm-eurocode-materials, norm-eurocode-structural) for wasm32-wasip2 from the frozen sources, with the settings of a lean release pass.
# 📦️ Result: ~/norms-web-cores/semio_hub_<component>_component.wasm (the name site-build.sh expects) and <component>.json (size, sha256, seconds, source state). Queue line: `shared web-core <component…>`.
# 🧊️ Builds in one target folder for all components (~/norms-web-cores/target), so a repeat goes on where it ended and later components reuse finished packages; remove it when all five are linked.
# 💽️ WEB_FLOOR_MB (15000): below it the call is ended; it starts with 3000 MB more. 🧠️ WEB_MEMORY (2200) MB booked, WEB_PARALLELISM (2).
# @see ./static-site-plan-2026-12-24.md
set -u
here=$(cd "$(dirname "$0")" && pwd); manifest="$HOME/norm-frozen/🌎️hub/Cargo.toml"; out="$HOME/norms-web-cores"
[ $# -gt 0 ] || { sed -n 's/^# //p' "$0" >&2; exit 2; }
[ -f "$manifest" ] || { echo "no frozen tree: $manifest" >&2; exit 2; }
floor=${WEB_FLOOR_MB:-15000}; memory=${WEB_MEMORY:-2200}; width=${WEB_PARALLELISM:-2}
cd "$here/../../../../../../.." || exit 2; mkdir -p "$out"
export SEMIO_OFFLOAD=never SEMIO_OFFLOAD_FLEET_FIRST=off SEMIO_FLEET_FETCH=off SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_REPO_SELF_REINSTALL=off CARGO_NET_OFFLINE=true
export SEMIO_BUILD_MODE=release CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_STRIP=symbols CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_INCREMENTAL=false
free_mb() { df -m "$HOME" | awk 'END{print $4}'; }
cargo_repo() { repo cargo --store=shared --configuration=release --parallelism=1 --language=en -- "$@"; }
sh "$here/ensure-store-mounted.sh"
cargo_repo metadata --offline --locked --format-version 1 --manifest-path "$manifest" >/dev/null 2>&1 || {
  cargo_repo update --workspace --offline --manifest-path "$manifest" || true
  cargo_repo metadata --offline --locked --format-version 1 --manifest-path "$manifest" >/dev/null || { echo "[web-core] the Hub lock does not fit the frozen state" >&2; exit 2; }
}
# 🔎️ A frozen tree with a doubled module, an unparsable Cargo.toml or an unresolved app-surface name starts no core.
sh "$here/norm-sync-all.sh" --check || exit 2
failed=0
for name in "$@"; do
  have=$(free_mb); [ "$have" -ge $((floor + 3000)) ] || { echo "[web-core] $name: not started, $have MB free, needs $((floor + 3000))"; failed=3; break; }
  work=$(mktemp -d "$out/.$name.XXXXXX"); began=$(date +%s); echo "[web-core] $name: start $(date +%T), $have MB free"
  repo capacity run --memory="$memory" --cpu=4 -- repo cargo --store=isolated --configuration=release --parallelism="$width" --language=en -- \
    rustc -p "semio-hub-$name-component" --lib --release --target wasm32-wasip2 --locked --crate-type cdylib --target-dir "$out/target" --manifest-path "$manifest" &
  pid=$!; trap 'kill -TERM "$pid" 2>/dev/null; rm -rf "$work"; exit 143' INT TERM
  while kill -0 "$pid" 2>/dev/null; do sleep 10; [ "$(free_mb)" -ge "$floor" ] || { echo "[web-core] $name: $(free_mb) MB free, ending"; kill -TERM "$pid" 2>/dev/null; }; done
  wait "$pid"; code=$?; core="$out/target/wasm32-wasip2/release/semio_hub_$(echo "$name" | tr - _)_component.wasm"; [ -f "$core" ] || core=$(find "$out/target/wasm32-wasip2/release" -name "semio_hub_$(echo "$name" | tr - _)_component*.wasm" -newer "$work" 2>/dev/null | head -1)
  if [ "$code" -eq 0 ] && [ -n "$core" ]; then
    file="semio_hub_$(echo "$name" | tr - _)_component.wasm"; cp -c "$core" "$out/$file"
    printf '{"component":"%s","bytes":%s,"sha256":"%s","seconds":%s,"frozenAt":"%s"}\n' "$name" "$(stat -f %z "$out/$file")" "$(shasum -a 256 "$out/$file" | cut -d' ' -f1)" "$(($(date +%s) - began))" "$(cat "$HOME/norm-frozen/.frozen-at" | tr -d '\n"' | cut -c1-120)" | tee "$out/$name.json"
  else failed=1; fi
  echo "[web-core] $name: exit $code after $(($(date +%s) - began)) s, $(free_mb) MB free"; rm -rf "$work"
done
exit "$failed"
