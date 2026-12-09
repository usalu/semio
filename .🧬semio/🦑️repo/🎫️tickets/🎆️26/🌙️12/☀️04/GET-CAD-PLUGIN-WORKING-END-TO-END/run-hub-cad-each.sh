#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
for f in '🌎️hub/🧩️compositions/📐️cad/🧪️tests/🔬️convergence/🦀️.rs' '🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs' '🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🗂️registered-surfaces/🦀️.rs' '🌎️hub/🧩️compositions/📐️cad/🧪️tests/🔬️surface/🦀️.rs' '🌎️hub/🧩️compositions/📐️cad/🧪️tests/🔬️assembly/🦀️.rs'; do
  echo "== $f"; repo test-file -- "$f"; echo "exit $?"
done
