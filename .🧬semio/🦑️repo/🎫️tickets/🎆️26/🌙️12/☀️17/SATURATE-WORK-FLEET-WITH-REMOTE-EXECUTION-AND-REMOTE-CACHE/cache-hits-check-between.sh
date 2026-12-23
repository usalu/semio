#!/bin/sh
# Run by the check chain after the serving-fix test: the overlay fix's own test, then the one red test of sidecar-lease in an overlay built with the fix.
OUT="$1"; C="$HOME/.local/share/semio"; H="$C/cache-hits"; L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
T="${OUT%/🗑️generated/cache-hits/checks}"
cp "$OUT/check-compress.log" "$OUT/check-compress-first.log" 2>/dev/null
CHECK_UNTIL=07:30 python3 -I "$T/cache-hits-check-all.py" "$OUT" compress="$H/stage-compress"
nice -n 15 repo stage test "$H/check-overlaypin-red" --language=en -- "$L/🚉️land/🧪️tests/🟦️.ts" > "$OUT/overlaypin-red.log" 2>&1
echo "overlaypin red run exit $?"
nice -n 15 repo stage test "$H/check-overlaypin" --language=en -- "$L/🚉️land/🧪️tests/🟦️.ts" > "$OUT/overlaypin-test.log" 2>&1
echo "overlaypin land tests exit $?"
nice -n 15 repo stage test "$H/check-overlayproof" --language=en -- "$L/🚢️fleet-status/🧪️tests/🟦️.ts" > "$OUT/overlayproof.log" 2>&1
echo "overlayproof fleet-status test exit $?"
N="$L/🌐️remote-execution"
for s in check-need-red stage-need; do
  nice -n 15 repo stage test "$H/$s" --language=en -- "$N/🧪️tests/🧮️need-admission/🟦️.ts" "$N/🧪️tests/🧮️need-placement/🟦️.ts" "$N/🧪️tests/🎟️lease/🟦️.ts" "$N/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts" > "$OUT/$s.log" 2>&1
  echo "$s need tests exit $?"
done
