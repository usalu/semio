#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
generated="$here/🗑️generated"
store="$root/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
if [ "${1:-}" != --granted ]; then
  if [ "$#" -gt 0 ]; then
    while kill -0 "$1" 2>/dev/null; do
      ps -p "$1" -o command= | rg -q 'link-probe\.sh hydration-receipt-current' || exit 2
      sleep 10
    done
  fi
  CAD_OVER_PCT=175 CAD_CAP_MB=3136 exec sh "$here/admit.sh" 1792 1 sh "$here/native-store-regressions.sh" --granted
fi

export TMPDIR="$generated/native-followup-tmp"
mkdir -p "$TMPDIR"
summary="$generated/native-store-regressions-summary.txt"
: > "$summary"
status=0
run() {
  label=$1; directory=$2; shift 2
  verdict=0
  sh "$here/link-probe.sh" "$label" "$directory" "$@" || verdict=$?
  echo "$label exit $verdict" >> "$summary"
  if [ "$verdict" -ne 0 ]; then status=$verdict; fi
}
run transaction-inverse-page-isolated "$store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust" test -p semio-os-store-sync-tests-2 --test transaction_inverse_page -- --nocapture
codec="$store/📦️codec/📦️packages/🦀️rust"
run owned-record-text-current "$codec" test -p semio-os-store-codec-registry --lib original_owned_record_receiving_moves_text_backing_into_the_typed_result -- --nocapture
run owned-pack-writer-current "$codec" test -p semio-os-store-codec-registry --lib writing::tests:: -- --nocapture
echo done >> "$summary"
exit "$status"
