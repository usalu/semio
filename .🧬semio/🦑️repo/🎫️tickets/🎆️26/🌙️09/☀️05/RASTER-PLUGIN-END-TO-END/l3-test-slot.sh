#!/usr/bin/env bash
# usage: bash l3-test-slot.sh [bun|rust|all] [step 1-6 ...]   (default: all 1 2 3 4 5 6)
# One cargo at a time from /private/tmp/l3, SEMIO_OFFLOAD=never, one 1,280 MB grant. TERM/INT/HUP ends its own children and starts no next step.
# See l3-test-slot-2026-12-24.md.
L3=/private/tmp/l3
LIVE=/Users/ueli/Documents/semio
TICKET="$LIVE/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
G="$TICKET/🗑️generated"
BUN="${BUN:-$LIVE/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun}"
REPO="${REPO:-repo}"
SELF="$TICKET/l3-test-slot.sh"
MODE=${1:-all}; [ $# -gt 0 ] && shift
STEPS=" ${*:-1 2 3 4 5 6} "
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
ANY="$RA/🏅️standards/🔖️1/🪆️subsets/✳️any"
W="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker"
child=; links=(); failed=()

descendants() { local p; for p in $(pgrep -P "$1" 2>/dev/null); do descendants "$p"; echo "$p"; done; }
stop() {
  trap '' TERM INT HUP
  if [ -n "$child" ]; then
    local ids; ids="$(descendants "$child") $child"
    kill -TERM $ids 2>/dev/null; kill -TERM -- "-$child" 2>/dev/null
    for _ in $(seq 50); do kill -0 $ids 2>/dev/null || break; sleep 0.2; done
    kill -KILL $ids 2>/dev/null; kill -KILL -- "-$child" 2>/dev/null
  fi
  echo "stopped $(date +%T)"; exit 143
}
unlink_modules() { local l; for l in "${links[@]}"; do [ -L "$l" ] && rm "$l"; done; links=(); }
link_one() { [ -e "$2" ] || [ -L "$2" ] || { ln -s "$1" "$2" && links+=("$2"); }; }
link_modules() {
  local e n i
  mkdir -p "$L3/node_modules"
  for e in "$LIVE"/node_modules/* "$LIVE"/node_modules/.bin; do
    n=${e##*/}
    if [[ $n == @* && -d "$L3/node_modules/$n" && ! -L "$L3/node_modules/$n" ]]; then
      for i in "$e"/*; do link_one "$i" "$L3/node_modules/$n/${i##*/}"; done
    else link_one "$e" "$L3/node_modules/$n"; fi
  done
}
run() {
  local name=$1 rc; shift
  local log="$G/l3-slot-$name.txt"
  echo "start $name $(date +%T)"
  "$@" > "$log" 2>&1 & child=$!
  wait "$child"; rc=$?; child=
  echo "$name rc=$rc $(date +%T)"
  grep -aE '^(error|test result)|FAILED|panicked|^ *[0-9]+ (pass|fail)$' "$log" | cut -c1-220 | head -30
  [ "$rc" -gt 128 ] && exit "$rc"
  [ "$rc" -eq 0 ] || failed+=("$name")
}
ts() { [ "$MODE" = rust ] || run "$1" "$BUN" test "./$2"; }
rs() {
  [ "$MODE" = bun ] && return
  local name=$1 manifest=$2 crate=$3; shift 3
  run "$name" "$REPO" cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast --manifest-path "$manifest" -p "$crate" --lib -- "$@"
}
want() { [[ $STEPS == *" $1 "* ]]; }

cd "$L3" || exit 2
if [ "$MODE" != bun ] && [ -z "${L3_SLOT_GRANTED:-}" ]; then
  set -m
  trap stop TERM INT HUP
  L3_SLOT_GRANTED=1 "$REPO" capacity run --memory=1280 --cpu=2 -- bash "$SELF" "$MODE" $STEPS & child=$!
  wait "$child"; exit $?
fi
set -m
trap unlink_modules EXIT
trap stop TERM INT HUP
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off CARGO_NET_OFFLINE=true RUST_MIN_STACK=67108864
mkdir -p "$G"
link_modules

if want 1; then
  ts 1-replay-ts "$ANY/🧬️schema/🧬️mutations/🧪️tests/🧱️tile-edits/🟦️.ts"
  rs 1-replay-rs "$RA/Cargo.toml" semio-s-artifact-raster-raster-mutations replaying_and_undoing_asks_for_no_blob_the_history_does_not_name
fi
if want 2; then
  ts 2-backup-ts "$W/💼️document-backup/🧪️tests/🟦️.ts"
  ts 2-record-ts "$W/📁️folder/📒️record/🧪️tests/🟦️.ts"
fi
if want 3; then
  ts 3-sweep-ts "$W/🧱️blob-cache/🧪️tests/🧹️sweep/🟦️.ts"
  ts 3-collection-ts "$W/🧱️blob-cache/🧪️tests/♻️collection/🟦️.ts"
  rs 3-listing-rs Cargo.toml semio-os-store-ledger a_listing_matches_its_fixture
fi
if want 4; then
  rs 4-rebase-undo-rs "$RA/Cargo.toml" semio-s-artifact-raster-raster-editor-documents-tests import a_deleted_anchor
fi
if want 5; then
  ts 5-compositor-ts "🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🪟️bounded/🧪️tests/🟦️.ts"
  rs 5-compositor-rs Cargo.toml semio-framework-pixels-bounded a_bounded_view
fi
if want 6; then
  if [ -d "$ANY/✏️editor/🎞️reserved-import/🪜️base64/📏️admission" ]; then
    ts 6-admission-ts "$ANY/✏️editor/🎞️reserved-import/🪜️base64/📏️admission/🧪️tests/admission.test.ts"
    ts 6-fault-notices-ts "$ANY/🧪️tests/📢️fault-notices/🟦️.ts"
    rs 6-admission-rs "$RA/Cargo.toml" semio-s-artifact-raster-raster-import-ingress admission::
    rs 6-resource-policy-rs "$RA/Cargo.toml" semio-s-artifact-raster-raster-editor raster_mounted_pixel_policy
  else
    echo "step 6 skipped: l3-large-import-stage1.patch is not applied"; [ "$STEPS" = " 6 " ] && failed+=(6-not-applied)
  fi
fi
echo "done $(date +%T), failed: ${failed[*]:-none}"
[ ${#failed[@]} -eq 0 ]
