#!/bin/bash
# runs every FEM engine crate's tests in lane m4 (debug), one log per crate
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/ws28"
for c in 🕸️mesh 🕸️mesh/🧬️derived 🧮️analyses 🧮️analyses/🧩️assembly 🧮️analyses/🗂️model ⚖️static 📏️elements2d 🧱️elements3d 🏗️model 🔢️sparse 🔢️sparse/🔁️pcg 🔢️sparse/🎵️subspace 🔢️sparse/🔺️ldlt ➗️formulation ➕️algebra 📮️payload-turns; do
  n=$(echo "$c" | tr '/' '_' | md5sum | cut -c1-6)
  echo "$c" > "$G/eng-$n.name"
  "$D/ws21-cargo.sh" "$G/eng-$n.txt" "$c" test --no-fail-fast
done
echo done > "$G/eng-done"
