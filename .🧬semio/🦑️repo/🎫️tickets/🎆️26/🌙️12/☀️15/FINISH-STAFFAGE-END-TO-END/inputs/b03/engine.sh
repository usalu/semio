#!/bin/sh
# usage: engine.sh <tag> <assets comma> <scales comma> <jobs for look>
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END/🗑️generated/b03"
( repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END/🧰️b03-look.ts" --jobs "$4" --png "$G/engine" > "$G/$1.look.log" 2>&1 ; echo "exit $?" >> "$G/$1.look.log" ) &
( repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️check-styles-all.ts" --asset "$2" --scale "$3" > "$G/$1.styles.log" 2>&1 ; echo "exit $?" >> "$G/$1.styles.log" ) &
for a in $(echo "$2" | tr ',' ' '); do
  repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a" --no-progress $5 > "$G/$1.check.$a.log" 2>&1 ; echo "exit $?" >> "$G/$1.check.$a.log"
done
wait
