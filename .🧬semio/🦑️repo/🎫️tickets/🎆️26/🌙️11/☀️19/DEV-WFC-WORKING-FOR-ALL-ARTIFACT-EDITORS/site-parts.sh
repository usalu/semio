#!/bin/zsh
# 🧩️ Builds the wfc static site from a built component core, step by step from the serving copy, without the graph service.
# Usage: site-parts.sh <core.wasm> <destination> [--release]
# It stops at the first failing step and removes its own work folder. A core whose contract the TypeScript side does not
# admit is refused before Vite runs. Environment, all optional:
#   SITE_SURFACE_WASM, SITE_GRAPH_WASM  built engine wasm (else the prototype packages, which it reports)
#   SITE_WASM_BINDGEN, SITE_WASM_OPT    the tools for those engines
#   SITE_NEED_GB                        free space the start requires (16)
#   SITE_TRANSPILER                     semio-native-transpile (else the one of the products store)
export LC_ALL=en_US.UTF-8
here=${0:A:h}; live=/Users/ueli/Documents/semio; copy=$HOME/.cache/semio-wfc/serve2
die() { print -r -- "refused: $1" >&2; exit 1 }
usage="usage: site-parts.sh <core.wasm> <destination> [--release]"
[ $# = 2 ] || { [ $# = 3 ] && [ "$3" = --release ] } || die "$usage"
core=${1:A}; destination=${2:A}; mode=prototype; [ "$3" = --release ] && mode=release
[ -f "$core" ] || die "no core at $core"
[ -d "$destination" ] || die "no destination folder $destination"
case $destination/ in $live/*|$copy/*) die "the destination lies inside a checkout" ;; esac
[ -f "$copy/📋️project.json" ] && [ -d "$copy/node_modules/vite" ] || die "no installed serving copy at $copy"
free=$(( $(df -k /System/Volumes/Data | awk 'NR==2{print $4}') * 1024 / 1000000000 ))
[ $free -ge ${SITE_NEED_GB:-16} ] || die "$free GB free, ${SITE_NEED_GB:-16} GB needed"

bun=($HOME/Library/Caches/semio/runtimes/bun/*/bun); bun=$bun[1]
for variable in ${(k)parameters[(I)(SEMIO|NX|CARGO|VITE|S)_*]}; do unset $variable; done
unset REPO_ROOT
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_MODE=$mode
work=$HOME/.cache/semio-wfc/site-parts-$$
products=$copy/.cache/b/p/m
attached=off
cleanup() {
  [ $attached = on ] && hdiutil detach "$products" >/dev/null 2>&1
  [ -d "$work" ] && rm -rf "$work"
}
trap cleanup EXIT INT TERM
mkdir -p "$work" || die "cannot create $work"

step() { print -r -- "== $1"; shift; "$@" || die "step failed: $step_name" }
if ! mount | grep -qF " on $products "; then
  cp -c $live/.cache/b/p/fixed.dmg "$work/products.dmg" || die "cannot clone the products image"
  mkdir -p "$products"
  hdiutil attach -nobrowse -owners on -mountpoint "$products" "$work/products.dmg" >/dev/null 2>&1 || die "cannot attach the products clone"
  attached=on
fi
transpiler=${SITE_TRANSPILER:-$products/browser/prototype/tools/native-transpile/darwin/semio-native-transpile}
[ -x "$transpiler" ] || die "no native transpiler at $transpiler"

os="$copy/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
step_name=support; step "shard worker and shim" node --experimental-transform-types "$here/site-parts-support.ts" "$copy" "$products" $mode
step_name=module; step "module from the core (refuses a core that does not fit)" node --experimental-transform-types "$here/site-parts-module.ts" "$copy" "$core" "$products" $mode "$transpiler" "$work"
step_name=canvas; step "canvas assets" node --experimental-transform-types "$here/site-parts-canvas-assets.ts" "$copy" "$products" $mode
step_name=engines; step "engines" node --experimental-transform-types "$here/site-parts-engine.ts" "$copy" "$products" $mode
if [ $mode = release ]; then
  for part in infinite/$mode/fonts browser/$mode/sessions/bitmap; do
    mkdir -p "$products/${part:h}" && rm -rf "$products/$part" && cp -R "$products/${part/$mode/prototype}" "$products/$part" || die "cannot take over $part"
  done
fi
export SEMIO_PLUGIN=bitmap SEMIO_RENDERER=react SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SEMIO_VITE_CACHE_DIRECTORY="$products/vite-cache"
vite() { cd "$os" && nice -n 10 $bun "$copy/node_modules/vite/bin/vite.js" build --config "$copy/✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --mode $mode --logLevel warn --outDir "$work/vite" --emptyOutDir 2> >(grep -v "didn't resolve at build time" >&2) }
step_name=vite; step "vite" vite
publish() { node --experimental-transform-types "$here/site-parts-publish.ts" "$copy" "$work/vite" "$destination" | grep -v "^packing" ; return $pipestatus[1] }
step_name=publish; step "publication" publish
