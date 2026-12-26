#!/bin/sh
# 🧱️ Builds the combined source of the second plugin build from zero: .cache/native-mcp/final-src = gateway-src plus the
# change scripts in their order, each checked before and after. sh final-source.sh [--keep] (--keep: do not clone again).
# The same steps apply to the live tree one by one. Log: 🗑️generated/runtime/final-source.log
ROOT=/Users/ueli/Documents/semio
T="$(ls -d "$ROOT"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
F="$ROOT/.cache/native-mcp/final-src"
mkdir -p "$T/🗑️generated/runtime"; L="$T/🗑️generated/runtime/final-source.log"; : > "$L"
if [ "$1" != --keep ]; then
  rm -rf "$F" || exit 1
  cp -Rc "$ROOT/.cache/native-mcp/gateway-src" "$F" || exit 1
  rm -rf "$F/target"
fi
failed=0
step() {
  name="$1"; shift
  # the check before may answer "not applied" with exit 1; apply and the check after must succeed
  echo "== $name: before" >> "$L"; "$@" --check >> "$L" 2>&1
  echo "== $name: apply" >> "$L"; "$@" >> "$L" 2>&1 || { echo "FAILED $name (apply)" | tee -a "$L"; failed=1; return; }
  echo "== $name: after" >> "$L"; "$@" --check >> "$L" 2>&1 || { echo "FAILED $name (check after)" | tee -a "$L"; failed=1; return; }
  echo "ok $name"
}
P="python3"
step decode-batch        $P "$T/decode-batch/apply.py" --root "$F"
step decode-work-demand  $P "$T/decode-batch/fix-work-demand.py" --root "$F"
# diagnostic for the load units; take it out of the release build
step load-trace          $P "$T/load-trace/apply.py" --root "$F"
step runtime-ledger      $P "$T/runtime-ledger/apply.py" --root "$F"
step runtime-batch       $P "$T/runtime-batch/apply.py" --root "$F"
step combine-ids         $P "$T/combine-ids/apply.py" --root "$F"
step args-declare        $P "$T/args-declare/apply.py" --root "$F"
step camera-args         $P "$T/camera-args/apply.py" --root "$F"
step args-declare-more   $P "$T/args-declare-more/apply.py" --root "$F"
step args-law            $P "$T/args-law/install.py" --root "$F"
step file-argument       $P "$T/file-argument/apply.py" --root "$F"
step pickers             $P "$T/pickers/apply.py" --root "$F"
step draw-vector-export  $P "$T/draw-vector-export.py" "$F"
step media-refusal       $P "$T/media-refusal.py" "$F"
step small-error         $P "$T/small-error/apply.py" --root "$F"
step codec-burst         $P "$T/codec-burst-apply.py" --to "$F"
if [ -f "$T/load-fix/apply.py" ]; then step load-fix $P "$T/load-fix/apply.py" --root "$F"; else echo "missing load-fix (store agent)"; fi
step runtime-stall       $P "$T/runtime-stall/apply.py" --root "$F"
step digest-bulk         $P "$T/digest-bulk/apply.py" --root "$F"
step displaced-batch     $P "$T/displaced-batch/apply.py" --root "$F"
step head-alternative    $P "$T/head-alternative/apply.py" --root "$F"
step turn-length         $P "$T/turn-length/apply.py" --root "$F"
step replay-batch        $P "$T/replay-batch/apply.py" --root "$F"
# last: a source that does not load never reaches the build queue
sh "$T/loads.sh" "$F" | tee -a "$L"; grep -q "^DOES NOT LOAD" "$L" && failed=1
[ $failed -eq 0 ]
