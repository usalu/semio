#!/bin/sh
# 🔱️ Syncs the Trinity sources into the frozen copy shared with the GIS site and builds the release component there with plain Cargo, all errors in one pass. Usage: trinity.sh [sync | <cargo command and arguments>]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GRAPH-REWRITING-PRODUCTION-READY-FOR-PORT-GRAPHS"
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GIS-PLUGIN-PRODUCTION-READY/site"
cd /Users/ueli/Documents/semio || exit 1
python3 -I "$G/clone.py" ~/.g/gis ✏️s/🔌️plugins/🔱️trinity 🌎️hub/🧩️compositions/🔱️trinity ✏️s/🧑‍💻dev/🔱️trinity ✏️s/🧑‍💻dev/🎭️variants/♻️rewriting || exit 1
python3 "$G/placeholders.py" ~/.g/gis | tail -1
[ "$1" = sync ] && exit
mkdir -p "$T/🗑️generated/site"
cd "$G" || exit 1
if [ $# -gt 0 ]; then exec sh plain-cargo.sh "$@"; fi
exec sh plain-cargo.sh build --release --keep-going --config "$HOME/.g/release.toml" -p semio-hub-trinity-component --target wasm32-wasip2 --manifest-path 🌎️hub/Cargo.toml > "$T/🗑️generated/site/build-trinity.log" 2>&1
