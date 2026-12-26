# 🌱️ Sourced: environment of every build step in the frozen copy ($GIS_COPY, default ~/.g/gis), with the machine state of the live checkout.
live="${live:-$(cd "$(dirname "$0")/../../../../../../../.." && pwd)}"
copy="${GIS_COPY:-$HOME/.g/ui}"
bun="$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="${GIS_STATE:-$HOME/.g/state}" SEMIO_BUILD_MODE=release
export SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
export SEMIO_WASM_OPT_BIN="$( { ls -d "$live"/.cache/b/t/m/binaryen/*/*/bin/wasm-opt; ls -d "${GIS_COPY:-$HOME/.g/ui}"/.deps/*/node_modules/binaryen/bin/wasm-opt; } 2>/dev/null | head -1)" SEMIO_NATIVE_TRANSPILE_BIN="$HOME/.g/tools/bin/semio-native-transpile"
cores="${GIS_BUILD_CORES:-5}"
cd "$copy" || exit 2
