export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align/target CARGO_BUILD_BUILD_DIR=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align/target/build
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=package
export CARGO_ENCODED_RUSTFLAGS="$(printf -- '-Z\x1fthreads=1\x1f-Z\x1fshare-generics=y\x1f-C\x1flink-arg=--max-memory=536870912\x1f-C\x1flink-arg=-zstack-size=8388608')"
cd /Users/ueli/Documents/semio/🌎️hub
trap 'echo "TRAP TERM at $(date +%T)" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated/pane/direct.trace"' TERM
cargo build -p semio-hub-stdio-office-component --lib --target wasm32-wasip2 --profile wasm-prototype --config 'profile.wasm-prototype.inherits="dev"' --config 'profile.wasm-prototype.opt-level="s"' --config 'profile.wasm-prototype.codegen-units=16' --config 'profile.wasm-prototype.lto="off"' --config 'profile.wasm-prototype.incremental=false' --config 'profile.wasm-prototype.debug=0' --config 'profile.wasm-prototype.strip="symbols"' > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated/pane/direct.log" 2>&1
echo "exit $? at $(date +%T)" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated/pane/direct.trace"
