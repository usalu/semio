#!/bin/sh
# 🚢️ After a named build: keeps ~/.g/named.wasm for profiles, publishes the engine without names and bundles the site. Usage: ship.sh
here="$(cd "$(dirname "$0")" && pwd)"
export GIS_COPY="${GIS_COPY:-$HOME/.g/ui}" SEMIO_WASM_OPT="${SEMIO_WASM_OPT:-steps}" GIS_CARGO_HOME="$HOME/.g/cargo-home" GIS_TARGET="${GIS_TARGET:-$HOME/.g/target-ui}"
engine="$GIS_TARGET/wasm32-wasip2/release/semio_hub_gis_component.wasm"
if [ "$(stat -f %z "$engine")" -gt 300000000 ]; then rm -f "$HOME/.g/named.wasm"; cp -c "$engine" "$HOME/.g/named.wasm"; python3 -I "$here/strip-names.py" "$HOME/.g/named.wasm" "$engine" || exit 1; fi
sh "$here/publish.sh" || { tail -5 "$here/../🗑️generated/site/materialize-gis.log"; exit 1; }
for attempt in 1 2 3; do
  GIS_GRANTED=1 GIS_CATALOG=1 sh "$here/all.sh" > "$here/../🗑️generated/site/all.log" 2>&1 && { tail -2 "$here/../🗑️generated/site/all.log"; exit 0; }
  sleep 20
done
tail -3 "$here/../🗑️generated/site/all.log"; exit 1
