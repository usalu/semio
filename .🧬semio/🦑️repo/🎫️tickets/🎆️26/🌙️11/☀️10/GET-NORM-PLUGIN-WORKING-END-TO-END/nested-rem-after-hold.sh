#!/bin/bash
T="$(cd "$(dirname "$0")" && pwd)"
while [ -e "$T/publication-priority.hold" ]; do sleep 30; done
"$T/nested-rem.sh" "🗿️artifacts/🌍️en1997" en1997 f3 &
"$T/nested-rem.sh" "🗿️artifacts/⚡️din18599" din18599 r4 &
"$T/nested-rem.sh" "🗿️artifacts/📇️iso16757" iso16757 r6 &
"$T/nested-rem.sh" "🗿️artifacts/⚖️en1990" en1990 f5 &
"$T/nested-rem.sh" "🗿️artifacts/🪵️en1995" en1995 f5 &
wait
