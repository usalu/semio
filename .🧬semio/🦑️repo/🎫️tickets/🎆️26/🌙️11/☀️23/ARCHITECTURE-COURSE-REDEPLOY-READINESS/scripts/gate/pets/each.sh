#!/bin/sh
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/📚️course/🧪️tests
: > "$(dirname "$0")/each.txt"
grep -h -o '^\(for .*\)\?test(`\?"\?[^",`$]\{12,60\}' 🐕️pet-walk/🟦️.ts 🐕️pet-walk/🧭️cast-and-choices/🟦️.ts 🐕️pet-walk/📱️phone-pets/🟦️.ts | sed 's/.*test(`\?"\?//' | while read -r t; do
  r=$("$(dirname "$0")/pw.sh" "$t" 2>&1 | grep -E "^  [0-9]+ (passed|failed)|No tests" | tr '\n' ' ')
  echo "$t => $r" >> "$(dirname "$0")/each.txt"
done
echo DONE >> "$(dirname "$0")/each.txt"
