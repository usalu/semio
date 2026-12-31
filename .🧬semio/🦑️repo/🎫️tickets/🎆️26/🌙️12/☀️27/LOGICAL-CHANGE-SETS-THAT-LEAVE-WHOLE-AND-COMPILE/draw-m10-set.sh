#!/bin/sh
# usage: draw-m10-set.sh ; tries every 6 minutes, 15 times at most, to collect g1-m10's whole draw change (scope geometry, scene view, their Rust and tests) with whole-set.py; it refuses while m10 wrote one of the files in the last ten minutes. Prints the last answer. Rust names are not checked by the tool: read them before the stage is sent on.
cd /Users/ueli/Documents/semio || exit 9
T=$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS*); V=$(ls -d ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any); G="$V/🚪️io/📤️export/🧵️serializers/🎟️work/📐️scope-geometry"; W="$V/🧬️schema/🎬️scene"
i=0; while [ $i -lt 15 ]; do i=$((i+1)); { find "$G" "$W/👁️view" "$W/🎨️paint" -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.json' \); echo "$V/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/🧵️write/🦀️.rs"; } > /private/tmp/claude-501/s/249964323991/scratchpad/draw-seeds
set --; while IFS= read -r f; do set -- "$@" "$f"; done < /private/tmp/claude-501/s/249964323991/scratchpad/draw-seeds
python3 -u -I "$T/whole-set.py" m10 draw-m10-whole "Draw: g1-m10's scope geometry and scene view as one set, Rust and TypeScript with tests" "$@" > "$T/🗑️generated/draw-m10.log" 2>&1 && break; grep -q 'still being written' "$T/🗑️generated/draw-m10.log" || break; sleep 360; done
echo "tries $i"; cut -c1-260 "$T/🗑️generated/draw-m10.log" | tail -40
