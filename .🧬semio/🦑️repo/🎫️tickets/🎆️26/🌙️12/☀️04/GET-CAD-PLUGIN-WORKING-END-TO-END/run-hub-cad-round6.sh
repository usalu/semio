#!/bin/sh
cd /Users/ueli/Documents/semio
for f in \
 '🌎️hub/🧩️compositions/📐️cad/🧪️tests/🔬️convergence/🦀️.rs' \
 '🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs' \
 '🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🗂️registered-surfaces/🦀️.rs'; do
  echo "== $f"; repo test-file -- "$f"; echo "exit $?"
done
