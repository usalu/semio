# Environment of the pane on merged-7 (COMPONENT selects another component): an exact clone of the overlay xlsx-next, with the catalog generated from the clone's own sources.
source "${${(%):-%x}:A:h}/pane-run.env.sh"
export OVERLAY=${XLSX_RUN6:-/Users/ueli/.l/3f08/xlsx-run6}
export PANE_ROOT=$OVERLAY
export XLSX_HARNESS_SOURCES=$OVERLAY
export XLSX_PANE_CATALOG="$OVERLAY/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
export STDIO_WASM=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-pane-wasm/stdio-6.wasm
export OFFICE_WASM=${COMPONENT:-/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-pane-wasm/merged-7-slim.wasm}
export SEMIO_NATIVE_TRANSPILE_BIN=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-pane-wasm/semio-native-transpile
[ "${OFFICE_ONLY:-0}" != 1 ] || export STDIO_WASM=$OFFICE_WASM
