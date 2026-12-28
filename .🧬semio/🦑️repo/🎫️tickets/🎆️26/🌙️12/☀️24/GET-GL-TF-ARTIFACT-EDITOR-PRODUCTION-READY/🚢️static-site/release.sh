#!/bin/zsh
# 🚀️ One command for the glTF editor release: snapshot, build, finish, trace the start, stage, check, place. Nothing is written outside the work folder unless every check is green. Never runs git in the target.
# usage: release.sh [<pages-folder>]   (default /Users/ueli/Documents/gltf.semio-tech.com)
#   SEMIO_RELEASE_PRODUCTS=<folder>       finished component products (default: newest with the stdio-mesh component, release before prototype)
#   SEMIO_RELEASE_PROFILE=release|prototype  which component profile to publish (default: release when built, else prototype)
#   SEMIO_RELEASE_SOURCE=<folder>         sources to publish: the sealed cut the components were built from (default: the live tree)
#   SEMIO_RELEASE_DISTRIBUTION=<folder>   use a finished distribution instead of building one
#   SEMIO_RELEASE_WORK=<folder>           work folder (default /private/tmp/semio-gltf-release)
#   SEMIO_RELEASE_KIND=preview|release    preview (default) says on the page that models may not open in later versions
#   SEMIO_RELEASE_MEMORY=<bytes>          memory cap of the bundler (default 2 GB)
#   CHECK_WALK=0                          no browser check; the site is staged and scanned but never placed
set -e -u -o pipefail
here=${0:A:h}; live=$here; while [[ ! -e $live/.git ]]; do live=${live:h}; done
if [[ -z ${SEMIO_SITE_GRANT:-} ]]; then cd $live; exec env SEMIO_SITE_GRANT=1 SEMIO_LANGUAGE=${SEMIO_LANGUAGE:-en} repo capacity run --memory=4096 -- zsh ${0:A} "$@"; fi
(( $# <= 1 )) || { print -u2 "usage: release.sh [<pages-folder>]"; exit 2 }
pages=${1:-/Users/ueli/Documents/gltf.semio-tech.com}; pages=${pages:A}
peer="$live/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🚢️static-site"
distribution="$live/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution"
work=${SEMIO_RELEASE_WORK:-/private/tmp/semio-gltf-release}; mkdir -p $work; work=${work:A}
site=$work/site
export SEMIO_RELEASE_VARIANT=stdio-gltf SEMIO_RELEASE_KIND=${SEMIO_RELEASE_KIND:-preview}
[[ $SEMIO_RELEASE_KIND == (preview|release) ]] || { print -u2 "SEMIO_RELEASE_KIND is preview or release"; exit 2 }
free=$(df -g $work | awk 'NR==2 { print $4 }')
(( free >= 16 )) || { print -u2 "only $free GB free, at least 16 GB must stay"; exit 1 }
start=$SECONDS; step() { print "\n[release] $1 (+$(( SECONDS - start )) s)" }
bun=(/Users/*/Library/Caches/semio/runtimes/bun/*/bun(N[1])); (( $#bun )) || bun=($(command -v bun))

step "tests of the release stage"
node --experimental-vm-modules --test $distribution/📴️offline/🧪️tests/🟦️.ts $distribution/🗜️payload/🧪️tests/🟦️.ts $distribution/🏷️release/🧪️tests/🟦️.ts $distribution/🚀️boot/🩺️support/🧪️tests/🟦️.ts $here/release-config.test.mjs > $work/tests.log 2>&1 || { tail -30 $work/tests.log; exit 1 }

if [[ -n ${SEMIO_RELEASE_DISTRIBUTION:-} ]]; then
  step "distribution given: $SEMIO_RELEASE_DISTRIBUTION"
  rm -rf $work/dist; cp -R ${SEMIO_RELEASE_DISTRIBUTION:A} $work/dist
else
  products=${SEMIO_RELEASE_PRODUCTS:-}
  mode=
  for profile in ${=SEMIO_RELEASE_PROFILE:-release prototype}; do
    for candidate in ${products:-$live/.cache/b/p/m/c/*(N/om) $live/.cache/b/p/m}; do
      [[ -n $(print -l $candidate/browser/$profile/modules/🔺️stdio-mesh/*.core.wasm(N)) ]] && { products=${candidate:A}; mode=$profile; break 2 }
    done
  done
  [[ -n $mode ]] || { print -u2 "no finished products hold the stdio-mesh component; build them first (README.md, step 1)"; exit 1 }
  [[ $mode == release ]] || print "[release] WARNING prototype products: unoptimised core, assertions on; the size check decides whether it can be published"
  source=${SEMIO_RELEASE_SOURCE:-$live}; source=${source:A}
  step "snapshot of $source"
  python3 -I $here/snapshot.py $source $work/w $products $live
  cp $here/release.vite.config.ts $work/w/
  $bun[1] $peer/canvas-assets.ts $work/w $mode
  step "build ($mode products $(basename $products | cut -c1-12), browser store on)"
  (cd $work/w && env BUN_JSC_forceRAMSize=${SEMIO_RELEASE_MEMORY:-2147483648} SEMIO_RELEASE_LIVE=$live VITE_S_BROWSER_STORE=1 SEMIO_PLUGIN=stdio-gltf SEMIO_RENDERER=react SEMIO_BUILD_MODE=$mode NODE_ENV=production \
    SEMIO_VITE_CACHE_DIRECTORY=$work/w/.cache/b/p/m/vite-cache perl -e 'alarm 1500; exec @ARGV' nice $bun[1] --bun node_modules/vite/bin/vite.js build --config release.vite.config.ts --mode $mode) > $work/build.log 2>&1 || { failed=$?; tail -40 $work/build.log; print -u2 "[release] the build failed with status $failed"; exit 1 }
  rm -rf $work/dist; mv $work/w/release-dist $work/dist
fi

step "finish the distribution"
node $here/decorate.mjs $work/dist
step "trace which files a first start asks for"
export PLAYWRIGHT_BROWSERS_PATH="$live/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
node $here/trace-start.mjs $work/dist $work/start-files.json > $work/trace.log 2>&1 || { tail -20 $work/trace.log; print -u2 "[release] REFUSED: the finished distribution does not start"; exit 1 }
tail -1 $work/trace.log
step "stage: compress cores, notices, boot, offline worker, manifest"
if [[ -z ${CARGO_HOME:-} ]]; then
  for home in $(find $HOME/.l -maxdepth 6 -type d -path '*/m/cargo/home' 2>/dev/null); do [[ -d $home/registry/src ]] && { export CARGO_HOME=$home; break }; done
fi
rm -rf $site; mkdir -p $site
(cd $live && $bun[1] "$distribution/🏷️release/🟦️.ts" $work/dist $site $work/start-files.json) > $work/stage.log 2>&1 || { grep -av '^\[release\] [0-9]*/' $work/stage.log | tail -60; print -u2 "[release] REFUSED: the stage failed"; exit 1 }
tail -1 $work/stage.log
rm -rf $work/dist
print "gltf.semio-tech.com" > $site/CNAME
touch $site/.nojekyll

step "checks"
export SCAN_PRIVATE_WORDS=${SCAN_PRIVATE_WORDS:-$(git -C $live config user.name 2>/dev/null | tr ' ' ',' || true)}
zsh $here/check.sh $site $work/check || { print -u2 "[release] REFUSED: a check is red; the site stays in $site, $pages is untouched"; exit 1 }
if [[ ${CHECK_WALK:-1} != 1 ]]; then print "[release] CHECK_WALK=0: not placed; the unchecked site is in $site"; exit 0; fi

step "place into $pages"
[[ -d $pages ]] || { print -u2 "$pages does not exist"; exit 1 }
[[ -f $pages/CNAME ]] || print "gltf.semio-tech.com" > $pages/CNAME
if [[ ! -f $pages/README.md || $(grep -c . $pages/README.md) -le 1 ]]; then cp $site/README.md $pages/README.md; print "[release] README.md written (it was missing or only a heading)"; else print "[release] README.md kept as it is"; fi
node $peer/export.mjs $site $pages
(cd $pages && find . -type f ! -path './.git/*' -exec stat -f '%z %N' {} + | sort -rn | awk '{ n += 1; s += $1; if (NR <= 6) top = top "\n  " $0 } END { printf "[release] %d files, %d bytes; largest:%s\n", n, s, top }')
step "done; commit and push $pages yourself"
