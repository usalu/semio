#!/bin/sh
# The lock is synchronised offline first (repo crates only), because other machines change manifests in the shared tree.
# CAD_CRATES="-interaction-spec -interaction" limits the run to some crates (suffixes; _ is the root crate).
# The argument `build` compiles the libraries only; without it every test runs.
# CAD_STAGE=<stage folder> builds the live tree plus that stage in an overlay, for times when a shared file of another machine is missing.
# Runs every CAD workspace package's tests with explicit package scopes, so the capacity forecast uses per-package classes.
cd "$(dirname "$0")/../../../../../../.." || exit 2
M='✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml'
P=''
CAD_CRATES="${CAD_CRATES:-_ -spatial-archive -io -model -model-diff -modes -mutations -mut-documents -mut-nodes -mut-references -mut-slots -commands -config -editor -examples -host -inferences -interaction -interaction-commits -interaction-spec -kit -panels -picking -play -play-model-document -presence -testing -transform -transformation -transient -typology -viewer -catalog-building -catalog-energy -catalog-fem -catalog-shape -catalog-shape-curves -catalog-shape-edits -catalog-shape-solids -catalog-shape-surfaces -catalog-structure}"
for n in $CAD_CRATES; do [ "$n" = _ ] && n=''; P="$P -p semio-s-artifact-cad-cad$n"; done
# This ticket's manifest entries can fall back when the shared tree delivers an older copy.
I='✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/📦️packages/🦀️rust/Cargo.toml'
for entry in "semio-framework-hash $M" "semio-framework-pack $I"; do
  grep -Eq "^(\\[[a-z.-]+\\.)?${entry%% *}([ .=]|\\])" "${entry#* }" || { echo "missing entry ${entry%% *} in ${entry#* }: restore it before a round"; exit 3; }
done
V="${1:-test}"; F=--no-fail-fast; [ "$V" = build ] && F="--lib --keep-going"
[ -n "${CAD_STAGE:-}" ] || repo cargo --offload=never --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$M" || echo "lock sync failed; the locked build reports why"
export SEMIO_OFFLOAD=never
# Staged runs resolve offline instead of locked: the lock is the overlay's own staged copy, and `repo stage lock` would
# also lock every other workspace that depends on a staged manifest.
if [ -n "${CAD_STAGE:-}" ]; then exec repo stage cargo "$CAD_STAGE" --store=shared --configuration=prototype -- "$V" $P $F --offline --manifest-path "$M"; fi
exec repo cargo --offload=never --store=shared --configuration=prototype -- "$V" $P $F --locked --manifest-path "$M"
