#!/bin/bash
# 🔎️ Renders one acceptance board of a published asset: 3D body at every scale, 2D at every scale, every pose and one instant of every clip at 1:50. Usage: review.sh <folder> <slug>
set -e
K="$(cd "$(dirname "$0")" && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
F="$R/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/$1/$2/🔣️.json"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); O="$K/🗑️generated/review/$2"; mkdir -p "$O"; cd "$T"
run() { local out; for _ in 1 2 3; do out="$(python3 "$K/slot.py" "$BUN" "$@" 2>&1 </dev/null)"; if grep -q '^/.*\.png$' <<<"$out"; then grep '^/.*\.png$' <<<"$out" | tail -1; return; fi; sleep 2; done; echo "NOT RENDERED $*" >&2; tail -5 <<<"$out" >&2; return 1; }
for s in 50 100 200 500; do cp "$(run r3-sheet.ts --file "$F" --scale $s --no-rig)" "$O/a-3d-$s.png"; cp "$(run r3-2d.ts --file "$F" --scale $s --views light-solid)" "$O/b-2d-$s.png"; done
python3 -c "
import json,sys
a=json.load(open(sys.argv[1]))['asset']
for p in a['poses']:
  if not p.get('key'): print('pose',p['id'],0)
for c in a['clips']: print('clip',c['id'],round(c.get('durationS',c.get('duration',2))*.4,2))" "$F" | while read -r kind id t; do
  if [ $kind = pose ]; then cp "$(run r3-sheet.ts --file "$F" --scale 50 --only three-quarter --no-rig --pose "$id" </dev/null)" "$O/c-pose-$id.png"; else cp "$(run r3-sheet.ts --file "$F" --scale 50 --only three-quarter --no-rig --clip "$id" --t "$t" </dev/null)" "$O/d-clip-$id.png"; fi; done
"$R/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️oracles/.venv/bin/python" "$K/board.py" "$O"
echo "$O/board.png"
