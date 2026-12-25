#!/bin/sh
# Builds the nest2d and tool-run-operations test targets under the shared lock and runs the binaries after releasing it.
root="/Users/ueli/Documents/semio"
ticket="$(cd "$(dirname "$0")" && pwd)"
out="$ticket/🗑️generated"
export PATH="$PATH:$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f"
export RUST_MIN_STACK=67108864
run() {
    name="$1"; filter="$2"; shift 2
    "$ticket/nest-locked.sh" build --tests --keep-going --message-format=json-render-diagnostics "$@" > "$out/op-$name-build.log" 2>&1
    echo "exit $?" >> "$out/op-$name-build.log"
    grep -o "\"executable\":\"[^\"]*$filter[^\"]*\"" "$out/op-$name-build.log" | sed 's/^"executable":"//;s/"$//' | while read -r binary; do
        echo "== ${binary##*/}"
        "$binary" 2>&1
        echo "status $?"
    done > "$out/op-$name-run.log"
    echo done >> "$out/op-$name-run.log"
}
run nest2d nest --workspace --manifest-path "$root/✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/Cargo.toml"
run operations tool_run_operations -p semio-plugin-tool-run-operations --manifest-path "$root/Cargo.toml"
