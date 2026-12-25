#!/bin/sh
# wasm32-wasip2 library check, one job, of the framework crates in the component graph that the seal fixes touched in ~/.frz/ccx.
T=$(cd "$(dirname "$0")" && pwd)
set --
for p in semio-framework-kernel-history semio-framework-pixels semio-os-history semio-os-spr semio-os-store-initialization-replay semio-plugin semio-plugin-document-media semio-plugin-instance-children semio-plugin-instance-commands semio-plugin-instance-ladders semio-plugin-instance-members semio-plugin-runtime-exchange semio-os-inference semio-plugin-window-transient semio-ui-scene-doc semio-ui-scene-world3d semio-plugin-decl-app semio-plugin-decl-surface semio-plugin-instance-app semio-plugin-retained-command-operation; do set -- "$@" -p "$p"; done
SNAPSHOT="${SNAPSHOT:-$HOME/.frz/ccx}" exec sh "$T/converge-check-snapshot.sh" cargo check -j 1 --keep-going --lib --target wasm32-wasip2 --manifest-path "🌎️hub/Cargo.toml" "$@"
