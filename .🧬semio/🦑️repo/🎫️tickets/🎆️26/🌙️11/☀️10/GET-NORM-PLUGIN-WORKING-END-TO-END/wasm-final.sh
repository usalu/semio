#!/bin/sh
# 🔗️ wasm-final.sh <cargo arguments…>: builds with the repo's cargo until the final wasm cdylib unit, then links that unit with rustc under its own booking (FINAL_MEMORY, 2800 MB) and prints peak and seconds; with --target-dir the module lands where cargo would put it. The caller exports the profile variables (CARGO_PROFILE_RELEASE_*) and names the package with rustc -p … --crate-type cdylib or build --manifest-path …. WASM_MEMORY (2000) and WASM_PARALLELISM (2) book the cargo part. --captured <json> links a call saved earlier.
# @see ./wasm-final.py
export SEMIO_OFFLOAD=never SEMIO_OFFLOAD_FLEET_FIRST=off SEMIO_FLEET_FETCH=off SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_REPO_SELF_REINSTALL=off CARGO_NET_OFFLINE=true
exec python3 -I "$(cd "$(dirname "$0")" && pwd)/wasm-final.py" "$@"
