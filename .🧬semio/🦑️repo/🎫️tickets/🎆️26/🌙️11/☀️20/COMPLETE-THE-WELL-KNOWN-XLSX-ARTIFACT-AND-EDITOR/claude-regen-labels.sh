#!/bin/zsh
# usage: claude-regen-labels.sh [crate-key...]  (default: all stale label descriptors)
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR"
P="$R/✏️s/🔌️plugins"; L="$T/🗑️generated/contract"; EMIT="$L/emit"; mkdir -p "$EMIT"
typeset -A DIR PKG
DIR=(spatial-shape "$P/📐️cad/🧩️extensions/📐️spatial-shape" aec-structure "$P/📐️cad/🧩️extensions/🏛️aec-building-structure" aec-energy "$P/📐️cad/🧩️extensions/🔥️aec-building-energy" procedural "$P/📖️playbook/🧩️extensions/🌀️procedural" logic "$P/📜️imperative/🧩️extensions/🧠️logic" effect "$P/📜️imperative/🧩️extensions/📣️effect" control "$P/📜️imperative/🧩️extensions/🎮️control" math "$P/📜️imperative/🧩️extensions/🧮️math" text "$P/📜️imperative/🧩️extensions/📝️text")
PKG=(spatial-shape semio-s-plugin-cad-spatial-shape-component aec-structure semio-s-plugin-cad-aec-structure-component aec-energy semio-s-plugin-cad-aec-energy-component procedural semio-s-plugin-playbook-procedural-component logic semio-s-plugin-imperative-logic-component effect semio-s-plugin-imperative-effect-component control semio-s-plugin-imperative-control-component math semio-s-plugin-imperative-math-component text semio-s-plugin-imperative-text-component)
[ $# -eq 0 ] && set -- spatial-shape aec-structure aec-energy procedural logic effect control math text
rc=0
for c in "$@"; do
  W=$DIR[$c]; K=$PKG[$c]; C="$W/🧩️component"
  rm -rf "$EMIT/$c"; mkdir -p "$EMIT/$c"
  (cd "$W" && SEMIO_DESCRIBE_EMIT_DIR="$EMIT/$c" repo cargo --store=shared --configuration=prototype -- test -p $K descriptor_is_fresh) > "$L/emit-$c.txt" 2>&1; echo "$c emit exit $?"
  D=$(find "$EMIT/$c" -mindepth 1 -maxdepth 1 -type d | head -1)
  if [ -z "$D" ] || [ ! -s "$D/🔣️.json" ] || [ ! -s "$D/🛂️.descriptor.semio" ]; then echo "$c: no emitted pair"; rc=1; continue; fi
  cp "$D/🔣️.json" "$C/🔣️.json"; cp "$D/🛂️.descriptor.semio" "$C/🛂️.descriptor.semio"
  (cd "$W" && repo cargo --store=shared --configuration=prototype -- test -p $K descriptor_is_fresh) > "$L/verify-$c.txt" 2>&1; e=$?; echo "$c verify exit $e"; [ $e -ne 0 ] && rc=1
  df -h "$R" | tail -1
done
echo "overall exit $rc"; exit $rc
