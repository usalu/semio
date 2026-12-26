# sourced by map-deps.sh and map-one.sh: the map targets and the build environment
live=/Users/ueli/Documents/semio; cd "$live" || exit 2
T="$live/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GIS-PLUGIN-PRODUCTION-READY/site"; L=/private/tmp/claude-501/s/239517105492/scratchpad/tests
export GIS_COPY=$HOME/.g/ui RUST_MIN_STACK=134217728 GIS_CARGO_HOME=$HOME/.g/cargo-home CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 GIS_TARGET=$HOME/.g/target-map
M="✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap"; A="$M/🏅️standards/🔖️1/🪆️subsets/✳️any"; manifest="$M/Cargo.toml"; P=semio-s-artifact-gis-gismap
laws="$A/✏️editor/🧪️tests/🔬️laws/📦️packages/🦀️rust"
case $1 in
  rest)                 pkg=; dir=; kind=;;
  viewer)               pkg=$P-gismap; dir="$A/👁️viewer/📦️packages/🦀️rust"; kind="--lib";;
  tests-active-example) pkg=$P-gis2d-unit-tests; dir=$laws; kind="--test active-example"; crate=active_example;;
  tests-features)       pkg=$P-gis2d-unit-tests; dir=$laws; kind="--test features_tests"; crate=features_tests;;
  tests-panels)         pkg=$P-gis2d-unit-tests; dir=$laws; kind="--test panels_tests"; crate=panels_tests;;
  tests-load-units)     pkg=$P-gis2d-unit-tests; dir=$laws; kind="--test load_units"; crate=load_units;;
  tests-lib)            pkg=$P-gis2d-unit-tests; dir=$laws; kind="--lib";;
  editor-lib)           pkg=$P-gis2d; dir="$A/✏️editor/📦️packages/🦀️rust"; kind="--lib";;
  root|deep)            pkg=$P; dir="$M/📦️packages/🦀️rust"; kind="--lib";;
  framing)              pkg=semio-framework-surface-tiled-map-model; dir="🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🧮️model/📦️packages/🦀️rust"; kind="--lib"; manifest=Cargo.toml;;
  *) echo "targets: rest viewer tests-active-example tests-features tests-panels tests-load-units tests-lib editor-lib root framing deep"; exit 2;;
esac
[ "$kind" = --lib ] && crate=${pkg//-/_}
out="$GIS_TARGET/debug/build/$pkg"
gib=$(df -k "$HOME" | awk 'NR==2{print int($4/1048576)}')
[ "$gib" -ge 8 ] || { echo "only $gib GiB free"; exit 3; }
