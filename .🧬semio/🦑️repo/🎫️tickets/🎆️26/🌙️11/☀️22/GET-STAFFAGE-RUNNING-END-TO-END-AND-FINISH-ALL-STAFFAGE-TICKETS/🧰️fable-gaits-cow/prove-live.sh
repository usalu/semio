#!/bin/zsh
# prove-live.sh <log dir>: the final proofs on the live catalog, sequential inside one grant: repo capacity run --memory=1500 --language=en -- zsh prove-live.sh <log dir>; check CLI of the three task gaits with 17 and 33 balance samples, of the other landed gaits and the cow with 33, then the silhouette guard of every cow pose; one summary line each
here="${0:A:h}"; log="${1:A}"; mkdir -p "$log"; cd /Users/ueli/Documents/semio
check="🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts"; live="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
one() { repo tools exec bun -- "$check" --asset "$1" --samples "$2" > "$log/check-$1-$2.log" 2>&1; echo "check $1 --samples $2: exit $? $(shasum -a 256 < $live/*/$1/🔣️.json | cut -c1-16) $(grep -E '^ *(✓|✗)' "$log/check-$1-$2.log" | tr '\n' ' ' | cut -c1-200)" }
for a in walking-commuter pregnant-person parent-with-stroller; do one $a 17; one $a 33; done
one dairy-cow 33
repo tools exec bun -- "$here/measure-root.ts" "$live" --poses dairy-cow > "$log/measure-dairy-cow.log" 2>&1; echo "measure dairy-cow: exit $? PASS $(grep -c ' PASS$' "$log/measure-dairy-cow.log") FAIL $(grep -c ' FAIL$' "$log/measure-dairy-cow.log")"
for a in nurse-walking office-worker-carrying-laptop person-carrying-shopping-bags person-in-rain-poncho person-with-arm-sling postal-carrier city-bus; do one $a 33; done
