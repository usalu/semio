#!/bin/sh
# 🌐️ Builds the Forms site in the frozen copy on the single-app distribution route, one stage at a time, stopping at the first failure; a stage whose log ends in EXIT 0 is kept (delete the log to repeat it) and exit 75 is retried: site-chain-copy.sh [scratch checkout]
here=$(cd "$(dirname "$0")" && pwd -P); L="$here/🗑️generated/site"; export APP=${APP:-/private/tmp/claude-501/formsapp}
out=${1:-/private/tmp/claude-501/forms-site-proof}
os="🧰️framework/🛍️products/💻️os/🔨️modules"; fw="🧰️framework/🔨️modules"; lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; platform=$(uname -s | tr A-Z a-z)
catalog="$APP/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"; sessions="$APP/.cache/b/p/m/browser/release/sessions/forms"
dist="$APP/.cache/b/p/m/vite/release/$(printf 'os-dev:forms:react' | shasum -a 256 | cut -c1-16)/out"
mkdir -p "$L"
# The shell of the copy says which route it can take: the browser data folder and engine omission of newer sources, else the local routes and every engine.
if [ -d "$APP/$os/🏪️store/👷️worker/📁️folder/🌐️browser" ]; then data=/@browser; else data=/semio; fi
if [ -f "$APP/$os/🧑‍💻dev/⚙️engine/🧭️omission/🟦️.ts" ] && grep -q "modules: Readonly" "$APP/$os/🧑‍💻dev/⚙️engine/🧭️omission/🟦️.ts"; then
  engines=editor,graph; export SEMIO_SITE_ENGINES=$engines; else engines=surface,editor,graph,puzzle,flow; fi
echo "data folder $data, engines $engines"
done_(){ case "$(tail -1 "$L/$1.log" 2>/dev/null)" in "EXIT 0 "*) echo "$1 kept"; return 0;; *) return 1;; esac; }
clean(){ for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do [ "$name" = SEMIO_SITE_ENGINES ] || [ "$name" = SEMIO_WASM_OPT ] || unset "$name"; done
  export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off; }
# Exit 75 means the host had no room or a peer held a claim: the same stage is asked again, up to an hour of waiting turns.
retry(){ round=0; while :; do "$@"; code=$?; [ $code = 75 ] || return $code; round=$((round+1)); [ $round -lt 180 ] || return 75; echo "  retry $round after exit 75 $(date '+%H:%M:%S')"; sleep 20; done; }
fail(){ echo "$1 exit $2 $(date '+%H:%M:%S'), log: $L/$1.log"; exit "$2"; }
run(){ n=$1; done_ "$n" && return 0; echo "start $n $(date '+%H:%M:%S')"; retry sh "$here/site-stage.sh" "$@" || fail "$n" $?; echo "done $n"; }
logged(){ n=$1; shift; (cd "$APP" || exit 2; clean; export SEMIO_BUILD_MODE=release; echo "START $(date '+%H:%M:%S') $*"; "$@"; code=$?; echo "EXIT $code $(date '+%H:%M:%S')"; exit $code) > "$L/$n.log" 2>&1; }
direct(){ n=$1; done_ "$n" && return 0; echo "start $n $(date '+%H:%M:%S')"; retry logged "$@" || fail "$n" $?; echo "done $n"; }
reuse(){ n=$1; done_ "$n" && return 0
 extra=$5; [ "$extra" != - ] || extra=
 if (cd "$APP" && repo "$here/site-reuse.ts" "$n" "$2" "$3" "$4" $extra) > "$L/$n.log" 2>&1; then cat "$L/$n.log"; echo "EXIT 0 cloned $(date '+%H:%M:%S')" >> "$L/$n.log"; return 0; fi
 tail -1 "$L/$n.log"; shift 5; run "$n" "$@"; }
locks(){ for manifest in Cargo.toml 🧰️framework/Cargo.toml 🌎️hub/Cargo.toml; do lock_ "$manifest" --offline || lock_ "$manifest" || return $?; done; }
lock_(){ manifest_=$1; shift; repo cargo --store=shared --configuration=release --offload=never --language=en -- update --workspace "$@" --manifest-path "$manifest_"; }
room(){ free=$(df -g "$APP" | awk 'NR==2{print $4}'); [ "$free" -ge 14 ] || { echo "only ${free} GB free, a release build needs about 14"; exit 1; }; }
# The native driver and the tool sync only start under the root command authority the launcher mints.
launch(){ repo "$here/site-launch.ts" "$APP" "$@"; }
session(){ SITE_PLUGIN_CATALOG="$catalog" repo "$here/site-launch.ts" "$APP" "$os/🔌️plugin/📇️registry/📜️script.ts" session forms; }
# The bundler keeps its folder: an earlier output is moved aside so no stale file reaches the site.
bundle(){ [ ! -d "$dist" ] || mv "$dist" "$dist-$(date +%Y%m%d%H%M%S)" || return 1
  S_DATA_DIR=$data SEMIO_STATIC_SITE=1 SITE_PLUGIN_CATALOG="$sessions" repo "$here/site-launch.ts" "$APP" "$os/🧑‍💻dev/🚚️distribution/📜️script.ts" build forms react release || return $?
  [ -f "$dist/index.html" ] || { echo "no index.html in $dist"; return 1; }; }
publish(){ cd "$os/🧑‍💻dev/📦️packages/🟦️typescript" && repo ./📜️script.ts static-site forms "$dist" "$out"; }

# Clones go into the products partition, so it is mounted first, every run: a clone made before the mount would vanish under it.
mount_(){ [ "$(uname)" = Darwin ] || return 0; ! mount | grep -qF " $APP/.cache/b/p/m " || return 0
 rm -f "$L/support.log"; run support "$os/🔌️plugin/📦️packages/🟦️typescript" ./📜️script.ts support
 mount | grep -qF " $APP/.cache/b/p/m " || { echo "the products partition is not mounted"; exit 1; }; }

room
direct dependencies repo dependencies ensure --language=en
run deps-wasm-opt . "$lib/⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/📜️script.ts" prepare
mount_
[ -x "$APP/.cache/b/r/m/cargo/home/bin/wasm-bindgen" ] || direct deps-wasm launch "$lib/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/📜️script.ts" sync wasm
direct locks locks
d="$os/🔌️plugin/🖨️describe/📦️packages/🦀️rust"; reuse describe-tool "$d" release-tool "$d" - "$d" ./📜️script.ts release-tool --host-platform=$platform
d="$os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile"; reuse transpile "$d" release-tool "$d" - "$d" ./📜️script.ts build --host-platform=$platform
direct describe launch "$lib/🎛️commands/🚀️release/📜️script.ts" components describe forms --profile release
run catalogue "✏️s/🧑‍💻dev" ./🧩️catalog/📣️publication/📜️script.ts generate
direct session session
case $engines in *surface*) d="$fw/🗺️surface/📦️packages/🦀️rust"; reuse surface-wasm "$d" wasm "$d" - "$d" ./📜️script.ts wasm;; esac
d="$fw/✍️editor/📦️packages/🦀️rust"; reuse editor-wasm "$d" wasm "$d" - "$d" ./📜️script.ts wasm
d="$os/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust"; reuse graph-wasm "$d" wasm "$d" - "$d" ./📜️script.ts wasm
case $engines in *puzzle*) d="🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust"; run puzzle-wasm "$d" ./📜️script.ts wasm;; esac
case $engines in *flow*) d="$os/🌊️flow/🎁️browser-package/📦️packages/🦀️rust"; reuse flow-wasm "$d" wasm "$os/🌊️flow/📦️packages/🦀️rust" - "$d" ../../🏗️build/📜️script.ts wasm;; esac
run support "$os/🔌️plugin/📦️packages/🟦️typescript" ./📜️script.ts support
# A cloned font pack needs no pack tool: the font-assets stage only compiles it.
if ! done_ fonts; then d="$os/♾️infinite/📦️packages/🦀️rust"
 inputs="$fw/🖼️canvas/🔤️fonts $fw/🖼️assets/🔤️fonts $os/♾️infinite/🔤️fonts $d/📜️script.ts $os/♾️infinite/🧪️tests/🔬️rust-package-commands"
 if (cd "$APP" && repo "$here/site-reuse.ts" fonts "$d" fonts "$fw/🖼️canvas/🔤️fonts/📦️packages/🦀️rust" $inputs) > "$L/fonts.log" 2>&1; then echo "EXIT 0 cloned $(date '+%H:%M:%S')" >> "$L/fonts.log"; tail -2 "$L/fonts.log"
 else tail -1 "$L/fonts.log"; run font-assets "$fw/🖼️canvas/🔤️fonts/📦️packages/🦀️rust" ./📜️script.ts build; run fonts "$d" ./📜️script.ts fonts; fi; fi
run runtime-assets "$fw/🖼️canvas/📦️packages/🦀️rust" ./📜️script.ts stage-runtime-assets
run assets "$fw/🖼️assets/📦️packages/🟦️typescript" ./📜️script.ts build
room
run pass-forms . "$os/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts" pass --workspace 🌎️hub/Cargo.toml --component forms
direct bundle bundle
mkdir -p "$out/.git"; [ -f "$out/CNAME" ] || echo forms.semio-tech.com > "$out/CNAME"
rm -f "$L/static-site.log"
direct static-site publish
echo "site in $out: $(du -sh "$out" | cut -f1); look at it: cd $APP/$os/🧑‍💻dev/📦️packages/🟦️typescript && repo ./📜️script.ts static-site serve $out 8799"
