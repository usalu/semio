"""✍️ Replaces the hand-placed points of one stroke in an aquarell art sheet: python3 🧰️aquarell-redraw.py <sheet> <VIEW_> <id> "<[(x, y), …]>" (a drawing aid for corrections, not a generator)."""
import re, sys
sheet, view, ident, points = sys.argv[1:5]
path = f"🧰️aquarell-art-{sheet}.py"
source = open(path).read()
pattern = re.compile(r'(s\.(?:wash|glaze|ground|pencil)\(%s, f?"%s", f?"[a-z{}-]+", )\[.*?\](,|\))' % (re.escape(view), re.escape(ident)))
if not pattern.search(source):
    raise SystemExit(f"no stroke {view} {ident} in {path}")
open(path, "w").write(pattern.sub(lambda m: m.group(1) + points + m.group(2), source, count=1))
