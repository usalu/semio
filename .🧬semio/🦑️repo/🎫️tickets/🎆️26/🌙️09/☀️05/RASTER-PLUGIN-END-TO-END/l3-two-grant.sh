#!/usr/bin/env bash
# One capacity grant, three cargo checks in a row: run as `repo capacity run --memory=1280 --cpu=2 -- bash l3-one-grant.sh` from /private/tmp/l3.
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated"
cd /private/tmp/l3 || exit 2
run() { log="$G/l3-$1.txt"; manifest=$2; prefix=$3; name=$1; shift 3; p=(); for c in "$@"; do p+=(-p "$prefix$c"); done
  repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --lib --keep-going --manifest-path "$manifest" "${p[@]}" > "$log" 2>&1; echo "$name rc=$? $(date +%T)"; }
test_run() { log="$G/l3-$1.txt"; manifest=$2; prefix=$3; name=$1; shift 3; p=(); for c in "$@"; do p+=(-p "$prefix$c"); done
  repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast --lib --tests --manifest-path "$manifest" "${p[@]}" > "$log" 2>&1; echo "$name rc=$? $(date +%T)"; }
run pixels2 Cargo.toml semio-framework- pixels-pages pixels-gif-encoding image-detach pixels-raster pixels-vp8l-huffman pixels-colour pixels-decode-turn pixels-gif pixels-jpeg pixels-vp8l pixels-bmp pixels-psd pixels-tiff pixels-tiles pixels-vp8l-entropy pixels-webp pixels-adjust pixels-png pixels-psd-encode pixels-tile-cover pixels-vp8l-job pixels-content-fill pixels-ora pixels-image pixels-layer-style pixels-bounded pixels-resample pixels-export pixels-export-scale pixels-layer-style-render pixels-pattern pixels-quick-mask pixels-symmetry pixels-materialize pixels pixels-codecs
test_run test-leaf 🧰️framework/Cargo.toml semio-framework- pen-path pen-tool view-rotation
test_run test-pixels Cargo.toml semio-framework-pixels- colour tiles adjust psd psd-encode ora pattern symmetry tile-cover content-fill bounded resample png layer-style export-scale codecs
test_run test-raster "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" semio-s-artifact-raster-raster- descriptor descriptor-diff fault-notices asset-metadata owned-map content io-layered-import content-render
