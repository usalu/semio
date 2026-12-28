#!/bin/zsh
# 🚀️ One command for the draw release: snapshot, build, finish, trace the start, stage, check. The output folder appears only when every check is green.
# usage: release.sh <output-folder>
#        release.sh --check <output-folder>                runs every check, walk included, on a folder built with CHECK_WALK=0 and only then makes it placeable
#   SEMIO_RELEASE_SOURCE=<clone>                      build from a source clone instead of the live tree (its own .cache/b/p/m products by default); packaging and notices come from that tree too, checks stay the live ones
#   SEMIO_RELEASE_PACKAGING=<tree> · SEMIO_RELEASE_CUT=<tree>  packaging step for a clone cut before it existed · tree whose Cargo locks the shipped wasm was built from
#   SEMIO_RELEASE_PRODUCTS=<.cache/b/p/m/c/<digest>>  finished products (default: newest with the draw component)
#   SEMIO_RELEASE_DISTRIBUTION=<folder>               use a finished distribution instead of building one
#   SEMIO_RELEASE_WORK=<folder>                       work folder (default /private/tmp/semio-draw-release)
#   SEMIO_RELEASE_OVERLAY=<folder>                    rehearsal only: files laid over the snapshot (older products); the result cannot be placed
#   SEMIO_RELEASE_KIND=preview|release                preview (default) says on the page that drawings may not open later; release needs the recorded codec identity
#   SEMIO_RELEASE_MEMORY=<bytes>                      memory cap of the bundler (default 2 GB: with 4 GB it was killed beside running compilers)
#   SEMIO_RELEASE_WALK=<journey-id…|all>              journeys of the walk (default reload-keeps-the-drawing)
set -e -u -o pipefail
here=${0:A:h}; live=$here; while [[ ! -e $live/.git ]]; do live=${live:h}; done
if [[ ${1:-} == --check ]]; then
  (( $# == 2 )) || { print -u2 "usage: release.sh --check <output-folder>"; exit 2 }
  output=${2:A}; record=$output.release
  [[ -f $record.unwalked ]] || { print -u2 "$output has no build waiting for its walk"; exit 1 }
  (cd $output && find . -type f ! -path './.git/*' -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256) | diff - $record.unwalked > /dev/null || { print -u2 "$output changed since it was built"; exit 1 }
  CHECK_OUT=${SEMIO_RELEASE_WORK:-/private/tmp/semio-draw-release}/check zsh $here/check.sh $output ${=SEMIO_RELEASE_WALK:-reload-keeps-the-drawing} || { print -u2 "[release] REFUSED: a check is red; $output cannot be placed"; exit 1 }
  mv $record.unwalked $record; print "[release] every check is green; place.sh accepts $output"; exit 0
fi
(( $# == 1 )) || { print -u2 "usage: release.sh <output-folder>"; exit 2 }
output=${1:A}; record=$output.release
work=${SEMIO_RELEASE_WORK:-/private/tmp/semio-draw-release}; mkdir -p $work; work=${work:A}
[[ $output == *draw.semio-tech.com ]] && { print -u2 "release.sh never writes into the published folder; use place.sh"; exit 2 }
if [[ -d $output && -n "$(ls -A $output)" && ! -f $record && ! -f $record.unwalked && ! -f $record.rehearsal ]]; then print -u2 "$output holds files this script did not write"; exit 2; fi
rm -f $record $record.unwalked $record.rehearsal
free=$(df -g $work | awk 'NR==2 { print $4 }')
(( free >= 16 )) || { print -u2 "only $free GB free, at least 16 GB must stay"; exit 1 }
distribution=$live/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution
set_switches=()
for name in ${(k)parameters[(R)*export*]}; do
  case $name in
    VITE_*|SEMIO_TRIAL_*|SEMIO_RUNTIME_DIAGNOSTICS|*CROSSING*|*OPENING_GATE*|*OPENING_FAULT*|S_OS_PORT|S_HUB_URL|S_DATA_DIR) set_switches+=($name) ;;
  esac
done
(( $#set_switches )) && { print -u2 "[release] REFUSED: a release is never built with test or trial switches in the environment; unset ${(j:, :)set_switches} and run again"; exit 1 }
export SEMIO_RELEASE_KIND=${SEMIO_RELEASE_KIND:-preview}
[[ $SEMIO_RELEASE_KIND == (preview|release) ]] || { print -u2 "SEMIO_RELEASE_KIND is preview or release"; exit 2 }
if [[ $SEMIO_RELEASE_KIND == release ]]; then
  first="$live/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🧪️tests/🧫️fixtures/🧊️first-release/🔣️.json"
  node -e 'process.exit(/^[0-9a-f]{64}$/.test(require(process.argv[1]).packSchemaHash ?? "") ? 0 : 1)' "$first" || { print -u2 "[release] REFUSED: a real release needs the recorded codec identity (packSchemaHash) in $first"; exit 1 }
fi
print "[release] kind: $SEMIO_RELEASE_KIND"
start=$SECONDS; step() { print "\n[release] $1 (+$(( SECONDS - start )) s)" }

step "tests of the release stage"
node --experimental-vm-modules --test $distribution/📴️offline/🧪️tests/🟦️.ts $distribution/🗜️payload/🧪️tests/🟦️.ts $distribution/🏷️release/🧪️tests/🟦️.ts $distribution/🚀️boot/🩺️support/🧪️tests/🟦️.ts > $work/tests.log 2>&1 || { tail -30 $work/tests.log; exit 1 }

if [[ -n ${SEMIO_RELEASE_DISTRIBUTION:-} ]]; then
  step "distribution given: $SEMIO_RELEASE_DISTRIBUTION"
  rm -rf $work/dist; cp -Rc ${SEMIO_RELEASE_DISTRIBUTION:A} $work/dist
else
  from=${SEMIO_RELEASE_SOURCE:-$live}; from=${from:A}
  [[ -d $from/🧰️framework ]] || { print -u2 "not a source tree: $from"; exit 2 }
  products=${SEMIO_RELEASE_PRODUCTS:-}
  [[ -z $products && $from != $live ]] && products=$from/.cache/b/p/m
  if [[ -z $products ]]; then
    for candidate in $live/.cache/b/p/m/c/*(N/om); do
      [[ -n $(print -l $candidate/browser/*/modules/🖍️draw/*.core.wasm(N)) ]] && { products=$candidate; break }
    done
  fi
  [[ -n $products ]] || { print -u2 "no finished products hold the draw component"; exit 1 }
  products=${products:A}
  [[ -n $(print -l $products/browser/*/modules/🖍️draw/*.core.wasm(N)) ]] || { print -u2 "no draw component among the products in $products"; exit 1 }
  if [[ $products == $work/w/* ]]; then print -u2 "SEMIO_RELEASE_PRODUCTS must not lie inside the snapshot"; exit 2; fi
  mode=prototype; [[ -n $(print -l $products/browser/release/modules/🖍️draw/*.core.wasm(N)) ]] && mode=release
  [[ $mode == release ]] || print "[release] WARNING prototype products: assertions on, engines with names, larger and slower than a release"
  bun=(/Users/*/Library/Caches/semio/runtimes/bun/*/bun(N[1])); (( $#bun )) || bun=($(command -v bun))
  step "snapshot of the live sources"
  print "[release] sources: $from"
  python3 -I $here/snapshot.py $from $work/w $products
  cp $here/release.vite.config.ts $work/w/
  $bun[1] $here/canvas-assets.ts $work/w $mode
  (cd $work/w && $bun[1] $here/shard-worker.ts $work/w $mode)
  if [[ -n ${SEMIO_RELEASE_OVERLAY:-} ]]; then print "[release] REHEARSAL overlay $SEMIO_RELEASE_OVERLAY"; cp -R ${SEMIO_RELEASE_OVERLAY:A}/. $work/w/; fi
  step "build ($mode products $(basename $products | cut -c1-12), browser store on)"
  (cd $work/w && env BUN_JSC_forceRAMSize=${SEMIO_RELEASE_MEMORY:-2147483648} SEMIO_RELEASE_LIVE=$live SEMIO_RELEASE_SOURCE=$from VITE_S_BROWSER_STORE=1 SEMIO_PLUGIN=draw SEMIO_RENDERER=react SEMIO_BUILD_MODE=$mode NODE_ENV=production \
    SEMIO_VITE_CACHE_DIRECTORY=$work/w/.cache/b/p/m/vite-cache perl -e 'alarm 1500; exec @ARGV' nice $bun[1] --bun node_modules/vite/bin/vite.js build --config release.vite.config.ts --mode $mode) > $work/build.log 2>&1 || { failed=$?; tail -40 $work/build.log; print -u2 "[release] the build failed with status $failed (137 or 9: killed from outside, usually for memory; run again when the compilers are idle)"; exit 1 }
  grep -a "✓ built\|skipped" $work/build.log || true
  rm -rf $work/dist; mv $work/w/release-dist $work/dist
  sort -u $work/w/release-modules.txt > $work/modules.txt
fi

step "finish the distribution"
node $here/decorate.mjs $work/dist
step "trace which files a first start asks for"
PLAYWRIGHT_BROWSERS_PATH="$live/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" node $here/trace-start.mjs $work/dist $work/start-files.json > $work/trace.log 2>&1 || { tail -20 $work/trace.log; print -u2 "[release] REFUSED: the finished distribution does not start, see $work/trace.log"; exit 1 }
tail -1 $work/trace.log
step "stage: compress cores, notices, boot, offline worker, manifest"
if [[ -z ${CARGO_HOME:-} ]]; then
  for home in $HOME/.l/*/x/*/m/cargo/home(N/om); do [[ -d $home/registry/src ]] && { export CARGO_HOME=$home; break }; done
fi
print "[release] crate sources for the notices: ${CARGO_HOME:-the policy cargo homes}"
rm -rf $work/staged; mkdir -p $work/staged
# The packaging step and the notices come from the tree that is built, never from the live one (a clone cut before the
# packaging existed names a tree that carries it: SEMIO_RELEASE_PACKAGING).
source_tree=${SEMIO_RELEASE_SOURCE:-$live}; source_tree=${source_tree:A}
tools=${SEMIO_RELEASE_PACKAGING:-$source_tree}; tools=${tools:A}
packaging=$tools/${distribution#$live/}
[[ -f $packaging/🪪️site/🔣️.json ]] || { print -u2 "[release] REFUSED: $tools carries no packaging step; name a tree that does with SEMIO_RELEASE_PACKAGING"; exit 1 }
bun=(/Users/*/Library/Caches/semio/runtimes/bun/*/bun(N[1])); (( $#bun )) || bun=($(command -v bun))
(cd $tools && $bun[1] "$packaging/🏷️release/🟦️.ts" $work/dist $work/staged $work/start-files.json) > $work/stage.log 2>&1 || { grep -av '^\[release\] [0-9]*/' $work/stage.log | tail -60; print -u2 "[release] REFUSED: the stage failed, see $work/stage.log"; exit 1 }
tail -1 $work/stage.log
step "notices of what is in the package"
[[ -s $work/modules.txt ]] || { print -u2 "[release] REFUSED: no list of the modules the build emitted"; exit 1 }
rm -rf $work/notices
(cd $tools && $bun[1] $here/notices-list.ts $tools $work/staged $work/modules.txt $work/w ${SEMIO_RELEASE_CUT:-$source_tree} $work/notices) > $work/notices.log 2>&1 || { tail -30 $work/notices.log; print -u2 "[release] REFUSED: the notices could not be listed"; exit 1 }
node -e 'const report = require(process.argv[1]); for (const key of ["missing", "composed", "moreThanNotice"]) for (const line of report[key]) console.log(`[notices] ${key}: ${line}`); process.exit(report.missing.length ? 1 : 0)' $work/notices/report.json || { print -u2 "[release] REFUSED: a package has no licence text"; exit 1 }
node $here/relicense.mjs $work/staged $work/notices/LICENSES.txt $work/staged
rm -rf $work/dist
print "draw.semio-tech.com" > $work/staged/CNAME
print "# semio · draw\n\nhttps://draw.semio-tech.com" > $work/staged/README.md
touch $work/staged/.nojekyll

step "checks"
[[ ${CHECK_WALK:-1} == 1 ]] || print "[release] WARNING CHECK_WALK=0: no browser check runs; do not publish this site"
export SCAN_PRIVATE_WORDS=${SCAN_PRIVATE_WORDS:-$(git -C $live config user.name 2>/dev/null | tr ' ' ',' || true)}
CHECK_PACKAGES=$work/notices/packages.json CHECK_OUT=$work/check zsh $here/check.sh $work/staged ${=SEMIO_RELEASE_WALK:-reload-keeps-the-drawing} || { print -u2 "[release] REFUSED: a check is red; the site stays in $work/staged, $output is untouched"; exit 1 }

step "publish to $output"
rm -rf $output; mkdir -p ${output:h}; mv $work/staged $output
cp $work/notices/packages.json $output.packages.json
(cd $output && find . -type f ! -path './.git/*' -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256) > $record
if [[ -n ${SEMIO_RELEASE_OVERLAY:-} ]]; then mv $record $record.rehearsal; record=$record.rehearsal
elif [[ ${CHECK_WALK:-1} != 1 ]]; then mv $record $record.unwalked; record=$record.unwalked; fi
print "files $(wc -l < $record | tr -d ' ') · bytes $(find $output -type f -exec stat -f %z {} + | awk '{ s += $1 } END { print s }') · tree sha256 $(shasum -a 256 $record | cut -c1-64)"
print "largest:"; (cd $output && find . -type f -exec stat -f '%z %N' {} + | sort -rn | awk 'NR <= 8' | while read -r size name; do print "  $size  $(shasum -a 256 "$name" | cut -c1-16)  ${name#./}"; done)
step "done"
