#!/bin/sh
# Runs every CAD workspace package's tests with explicit package scopes, so the capacity forecast uses per-package classes.
cd "$(dirname "$0")/../../../../../../.." || exit 2
M='✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml'
P=''
for n in "" -spatial-archive -io -model -model-diff -modes -mutations -mut-documents -mut-nodes -mut-references -mut-slots -commands -config -editor -examples -host -inferences -interaction -interaction-spec -kit -panels -picking -play -play-model-document -presence -testing -transform -transformation -transient -typology -viewer -catalog-building -catalog-energy -catalog-fem -catalog-shape -catalog-shape-curves -catalog-shape-edits -catalog-shape-solids -catalog-shape-surfaces -catalog-structure; do P="$P -p semio-s-artifact-cad-cad$n"; done
exec repo cargo --offload=never --store=shared --configuration=prototype -- "${1:-test}" $P --no-fail-fast --locked --manifest-path "$M"
