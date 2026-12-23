# Environment of the pane for the whole browser run: the frozen copy `xlsx-run` (merged stage of 05:51 with the ShellHost pins, plus the TypeScript of features-large, see xlsx-run-copy.py).
# Set OFFICE_WASM to the component that was just built. Usage: (source ./pane-run.env.sh && NO_SERVE=1 zsh xlsx-pane-boot.sh) once, then zsh pane-serve.sh ./pane-run.env.sh in a terminal tab, then bun xlsx-run-all.ts.
export XLSX_PANE_CATALOG=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-pane-catalog
export MIN_DISK_GIB=18
export OVERLAY=/Users/ueli/.l/3f08/xlsx-run
export STDIO_WASM=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-native-wasm/target/wasm32-wasip2/debug/semio_hub_stdio_component.wasm
export OFFICE_WASM=${OFFICE_WASM:-/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-pane-wasm/merged-3.wasm}
export NATIVE=0
export MEMORY_MB=1024
