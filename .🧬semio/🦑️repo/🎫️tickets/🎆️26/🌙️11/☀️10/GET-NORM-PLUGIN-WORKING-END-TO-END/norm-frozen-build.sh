#!/bin/sh
# 🧊️ norm-frozen-build.sh <norm> <cargo args…>: syncs the norm's own folder into the frozen tree and runs the booked cargo there.
# 🪓️ `test-small` runs every crate but the five large ones with 1,700 MB, `test-large` only those five with 4,400 MB; a workspace run in one piece executes no test when one large unit is refused.
# 🧬️ `test-small` switches on semio-framework-value/testkit as `test-large` does through its dev-dependencies: one feature set, so both runs of every norm share the framework units.
# 🏅️ `golden <test name filters…>` runs only the named library tests of the five large crates and the scene crates (their feature set, so nothing shared is rebuilt) with SEMIO_UPDATE_GOLDEN=1, which rewrites assets in the frozen tree; carry them to live before the next sync of the norm.
# 🐢️ `test-small` keeps cheap units here (SEMIO_OFFLOAD_FLEET_FIRST=off): their 30 s deadline on the fleet cost up to 3 of 10 minutes, see offload-deadline-fallbacks-2026-12-23.md; NORM_FLEET_FIRST=on switches back.
# 🔀️ NORM_SPLIT=on (default for `test-large`, `off` switches it off) runs each editor's and viewer's test binary in up to four processes (test-split-runner.py). `repo cargo` strips CARGO_TARGET_*_RUNNER, so the runner goes in as Cargo configuration; no unit key changes.
# 🚚️ `test` never uses more than one job under a small booking, however many workers the fleet has: `test-small` therefore runs `build` first, which distributes and books its own memory; NORM_PREBUILD=off switches it off, NORM_BUILD_PARALLELISM (16) sets its width; it books about 4 GB at the start whatever the width, so it only runs with that much to spare.
# 🧾️ After compile errors a second pass builds everything else with --keep-going, so one run lists the errors of all crates.
# 🧠️ `test-large` books NORM_LARGE_MEMORY (4400): with less, its editor unit is refused in rounds of five minutes. NORM_MEMORY=4400 books more for the editor crate, whose unit needs 3.8 to 4.4 GB; run it alone after the rest.
# 🕳️ `test-small` leaves out the mutation leaves <norm>-mut-*: they hold no test (EN 1998: 83 of 84 ran none), but each test build of them takes about 3 GB; the mutations crate of `test-large` compiles their libraries.
# e.g. sh norm-frozen-build.sh en1995 test -p <crate> --all-targets --no-fail-fast --locked
set -eu
here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 2 ] || { echo "usage: $0 <norm> <cargo args…>" >&2; exit 2; }
norm=$1; shift
[ -f "$HOME/norm-frozen/.frozen-at" ] || { echo "no frozen tree: run python3 $here/norm-frozen-sync.py freeze" >&2; exit 2; }
# 🧩️ `shared shared-tests [crate suffix…]` tests the shared norm crates instead of one norm.
if [ "$norm" != "" ] && [ "$1" = shared-tests ]; then shift; code=0; sh "$here/norm-shared-tests.sh" "$@" || code=$?; exit "$code"; fi
# 🕸️ `shared wasm-check [component…]` checks the norm components for wasm32-wasip2.
if [ "$norm" != "" ] && [ "$1" = web-core ]; then shift; code=0; sh "$here/web-core.sh" "$@" || code=$?; exit "$code"; fi
if [ "$norm" != "" ] && [ "$1" = wasm-check ]; then shift; code=0; sh "$here/norm-wasm-check.sh" "$@" || code=$?; exit "$code"; fi
# 🧷️ The half-arrived IO rework of other machines stays out: see norm-foreign-overlay.py; remove these two calls when the frozen tree has it.
python3 -I -B "$here/norm-foreign-overlay.py" save "$norm" >/dev/null
python3 -I "$here/norm-frozen-sync.py" sync "$norm"
python3 -I -B "$here/norm-foreign-overlay.py" restore "$norm"
# Shared norm files changed in live since the last run come along; the log names each of them.
[ -n "${NORM_PRINT:-}" ] || python3 -I -B "$here/norm-shared-sync.py" --rs | sed "s/^/[norm-shared] /"
manifest=$(ls -d "$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/"*"$norm/Cargo.toml")
[ -f "$manifest" ] || { echo "no single workspace for $norm: $manifest" >&2; exit 2; }
cd "$here/../../../../../../.."
# 🛰️ NORM_OFFLOAD=distribute lets the fleet compile units, which needs a server store above its reserve.
export SEMIO_OFFLOAD="${NORM_OFFLOAD:-never}"
sh "$here/ensure-store-mounted.sh"
locked() { repo cargo --store=shared --configuration=prototype --parallelism=1 --language=en -- metadata --offline --locked --format-version 1 --manifest-path "$manifest" 2>&1 >/dev/null; }
if ! reason=$(locked); then
  [ -f "$manifest" ] || { echo "the frozen tree vanished: $manifest" >&2; exit 2; }
  repo cargo --store=shared --configuration=prototype --parallelism=1 --language=en -- update --workspace --offline --manifest-path "$manifest" || true
  reason=$(locked) || { printf '%s\n' "$reason" >&2; echo "the lock of $norm does not fit the frozen state" >&2; exit 2; }
  echo "[norm-frozen] $norm: lock fitted to the frozen state (frozen tree only)"
fi
# 🧹️ A build folder holds 16 GiB and one norm takes about 2 GiB of it: above NORM_LANE_FULL_MB in use, the crates of all other norms leave the idle folder; their units come back from the unit store. A busy folder refuses and stays as it is.
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
for lane in .cache/b/r/m/u/l/*/; do
  [ -z "${NORM_PRINT:-}" ] && [ -d "$lane" ] && [ "$(df -m "$lane" | awk 'END{print $3}')" -gt "${NORM_LANE_FULL_MB:-9000}" ] || continue
  for other in en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 din18599 din16798 din4108 iso16757 vdi3805; do
    [ "$other" = "$norm" ] || "$BUN" "$here/lane-drop-norm.ts" "$(basename "$lane")" "$other" --go 2>&1 | tail -1 | cut -c1-200 || true
  done
done
# 🧺️ Cargo leaves a final copy of every norm library beside the units (5 GB after ten norms); the ones of other norms go, Cargo copies them again when needed.
[ -n "${NORM_PRINT:-}" ] || for lane in .cache/b/r/m/u/l/*/t-*/debug; do [ -d "$lane" ] && find "$lane" -maxdepth 1 -type f \( -name '*semio_s_artifact_norm_*' -o -name '*semio-s-artifact-norm-*' \) ! -name "*norm_$norm*" ! -name "*norm-$norm*" -mmin +90 -delete 2>/dev/null || true; done
# 🪣️ The build image does not give freed blocks back by itself: below 30 GB free an idle image returns them first (about a minute).
[ -n "${NORM_PRINT:-}" ] || [ "$(df -m /System/Volumes/Data | awk 'END{print $4}')" -ge 30000 ] || sh "$here/image-return.sh" "$here/image-punch.py" 2>&1 | sed "s/^/[norm-frozen] /" || true
large="semio-s-artifact-norm-$norm semio-s-artifact-norm-$norm-editor semio-s-artifact-norm-$norm-viewer semio-s-artifact-norm-$norm-mutations semio-s-artifact-norm-$norm-examples"
# 🎬️ The scene goldens live in the scene crates, which are none of the five large ones.
golden_scenes() { find "$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts" -path "*$norm/*🎬️scene*" -name Cargo.toml -not -path '*/node_modules/*' -exec sed -n 's/^name = "\(semio-s-artifact-norm-[a-z0-9-]*scene[a-z0-9-]*\)".*/\1/p' {} + | sort -u; }
parallelism=${NORM_PARALLELISM:-4}
mode=$1
case $1 in
  test-small) shift; export SEMIO_OFFLOAD_FLEET_FIRST="${NORM_FLEET_FIRST:-off}"; set -- test --workspace --all-targets --no-fail-fast --locked --features semio-framework-value/testkit "$@"; for crate in $large; do set -- "$@" --exclude "$crate"; done; for crate in "semio-s-artifact-norm-$norm-mut-*"; do set -- "$@" --exclude "$crate"; done ;;
  test-large) shift; NORM_SPLIT=${NORM_SPLIT:-on}; set -- test --all-targets --no-fail-fast --locked "$@"; for crate in $large; do set -- "$@" -p "$crate"; done; NORM_MEMORY=${NORM_LARGE_MEMORY:-4400}; parallelism=${NORM_PARALLELISM:-1} ;;
  golden) shift; export SEMIO_UPDATE_GOLDEN=1; set -- test --lib --no-fail-fast --locked -- "$@"; for crate in $large $(golden_scenes); do shift; set -- test -p "$crate" "$@"; done; NORM_MEMORY=4400 ;;
esac
subcommand=$1; shift
if [ "${NORM_SPLIT:-off}" = on ] && [ "$subcommand" = test ]; then set -- --config "target.$(rustc -vV | sed -n 's/^host: //p').runner=['python3','-I','$here/test-split-runner.py']" "$@"; fi
NORM_MEMORY=${NORM_MEMORY:-1700}
# Every waiting unit holds a wrapper of about 280 MB: norm-queue.txt.parallelism caps how many wait at once, so that a run stays near its booking.
parallelism=$(cat "$here/norm-queue.txt.parallelism" 2>/dev/null || echo "$parallelism")
# A norm with many units of about 3 GB (EN 1998: mutations-text-*) has its own width and booking in norm-queue.txt.parallelism.<norm> and .memory.<norm>.
parallelism=$(cat "$here/norm-queue.txt.parallelism.$norm" 2>/dev/null || echo "$parallelism")
[ "$mode" != test-small ] || NORM_MEMORY=$(cat "$here/norm-queue.txt.memory.$norm" 2>/dev/null || echo "$NORM_MEMORY")
[ "${NORM_PRINT:-}" ] && { printf "%s " "$NORM_MEMORY" "$parallelism" "$subcommand" "$@"; echo; exit 0; }
# 🛡️ The disk-pressure collection drops units it takes for superseded; a file touched in each fingerprint folder keeps them for two hours.
keep_units() { find .cache/b/r/m/u/l -maxdepth 7 -type d -name fingerprint -exec sh -c 'for d; do touch "$d/semio-used"; done' _ {} + 2>/dev/null || true; }
trap keep_units EXIT
booked() { sub=$1; shift; repo capacity run --memory="$NORM_MEMORY" --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism="$parallelism" --language=en -- "$sub" --manifest-path "$manifest" "$@"; }
spare() { repo --language=en capacity status 2>/dev/null | sed -n 's/.*floor [0-9]* MB, \(-*[0-9]*\) MB spare.*/\1/p' | head -1; }
roomy() { tries=0; while [ "$tries" -lt 8 ]; do have=$(spare); [ "${have:-0}" -ge 4000 ] && return 0; tries=$((tries+1)); sleep 15; done; echo "[norm-frozen] $norm: only ${have:-0} MB spare, no fleet build first"; return 1; }
if [ "$mode" = test-small ] && [ "$SEMIO_OFFLOAD" = distribute ] && [ "${NORM_PREBUILD:-off}" = on ] && roomy; then
  (
    count=$#; while [ "$count" -gt 0 ]; do word=$1; shift; count=$((count-1)); [ "$word" != -- ] || { shift "$count"; break; }; [ "$word" = --no-fail-fast ] || set -- "$@" "$word"; done
    export SEMIO_OFFLOAD_FLEET_FIRST=on
    echo "[norm-frozen] $norm: building on the fleet first ($(date +%T))"
    repo cargo --store=shared --configuration=prototype --parallelism="${NORM_BUILD_PARALLELISM:-16}" --language=en -- build --manifest-path "$manifest" --keep-going "$@"
  ) || true
  echo "[norm-frozen] $norm: fleet build ended ($(date +%T)); testing"
fi
# 🚪️ A foreign process inside the build folder (a session's rustc test) sends cargo into a lane wait it never leaves (growth "lane-wait", Ledger InvalidData): the run starts only when the folder is free, after at most four minutes.
lane_busy() { [ -n "$(perl -e 'alarm 30; exec @ARGV' lsof -t +f -- "$PWD/.cache/b/r/m/u/l/p871e8" 2>/dev/null)" ]; }
flag="$here/🗑️generated/run-starting"; touch "$flag"
tries=0; while [ "$tries" -lt 40 ] && lane_busy; do [ "$tries" -gt 0 ] || echo "[norm-frozen] $norm: waiting until the build folder is free"; tries=$((tries+1)); sleep 8; done
( sleep 75; rm -f "$flag" ) >/dev/null 2>&1 &
seen=$(mktemp -d); { code=0; booked "$subcommand" "$@" || code=$?; echo "$code" > "$seen/code"; } 2>&1 | tee "$seen/log"
code=$(cat "$seen/code"); broken=$(LC_ALL=C grep -acE '^error: could not compile' "$seen/log" || true); rm -rf "$seen"
[ "$subcommand" = test ] && [ "$code" -ne 0 ] && [ "$broken" -gt 0 ] && [ -z "${SEMIO_UPDATE_GOLDEN:-}" ] || exit "$code"
echo "[norm-frozen] $norm: compile errors ended the run; building the rest to list all of them"
count=$#; while [ "$count" -gt 0 ]; do word=$1; shift; count=$((count-1)); [ "$word" = --no-fail-fast ] || set -- "$@" "$word"; done
booked build --keep-going "$@" || true
exit "$code"
