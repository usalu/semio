# Environment of the pane on the merged stage (features-large, overlay xlsx-next). Set OFFICE_WASM to the new Office component if it is built elsewhere.
# Usage: (source ./pane-merged.env.sh && NO_SERVE=1 zsh xlsx-pane-boot.sh) once, then zsh pane-serve.sh ./pane-merged.env.sh in a terminal tab.
export XLSX_PANE_CATALOG=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-pane-catalog
export MIN_DISK_GIB=18
export STAGE=/private/tmp/claude-501/s/120007659144/scratchpad/features-large
export OVERLAY=/Users/ueli/.l/3f08/xlsx-next
export STDIO_WASM=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-native-wasm/target/wasm32-wasip2/debug/semio_hub_stdio_component.wasm
export OFFICE_WASM=${OFFICE_WASM:-/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-native-wasm/target/wasm32-wasip2/debug/semio_hub_stdio_office_xlsx_prototype_component.wasm}
export NATIVE=1
