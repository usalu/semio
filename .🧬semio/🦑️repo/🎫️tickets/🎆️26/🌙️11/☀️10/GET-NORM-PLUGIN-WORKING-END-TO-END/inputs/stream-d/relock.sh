#!/bin/sh
cd /Users/ueli/Documents/semio
for n in "⚖️en1990" "🏋️en1991"; do
  repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path "✏️s/🔌️plugins/📕️norm/🗿️artifacts/$n/Cargo.toml"
  echo "relocked $n exit $?"
done
repo cargo --store=shared --configuration=prototype -- check --tests -p semio-s-artifact-norm-en1990-editor -p semio-s-artifact-norm-en1990-viewer -p semio-s-artifact-norm-en1991-editor -p semio-s-artifact-norm-en1991-viewer
echo "checked exit $?"
