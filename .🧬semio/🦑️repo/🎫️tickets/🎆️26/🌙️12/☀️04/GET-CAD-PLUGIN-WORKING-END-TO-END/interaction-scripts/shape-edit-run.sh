#!/bin/sh
# Runs every shape-edit event script through simulate-interaction.py.
here="$(cd "$(dirname "$0")" && pwd)"
assets="$here/../../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions"
for name in move copy rotate scale1d scale3d mirror booleanUnion booleanDifference booleanIntersection fillet chamfer trim split join explode offsetSurface extrudeCrv extrudeWire length area volume createAnchor; do
  for suffix in "" -cancel; do
    echo "=== $name$suffix"
    python3 -I "$here/../simulate-interaction.py" "$assets"/*"$name".json --scene "$here/shape-edit-scene.json" --script "$here/shape-edit-$name$suffix.json"
  done
done
