"""🔀️ What a view draws differently in two files of one person: shapes.py <id> <scale> <view> [before file] [after file] lists every shape that is new, gone or changed between the pre-ticket file (`$GEN/before/<id>.json`) and the catalog file, with kind, bone and solid hint of both, and whether the body solids of that scale differ."""
import glob, json, os, sys
K = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
C = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
a, scale, view = sys.argv[1:4]
before = sys.argv[4] if len(sys.argv) > 4 else os.path.join(K, "🗑️generated", "D", "before", f"{a}.json")
after = sys.argv[5] if len(sys.argv) > 5 else glob.glob(f"{C}/*/{a}/🔣️.json")[0]
A, B = (json.load(open(f))["asset"] for f in (before, after))
tell = lambda s: "-" if s is None else f"{s['kind']}{'/' + s['solid']['kind'] + s['solid'].get('sweep', '') if s.get('solid') else ''}@{s['bone']}{' stroke' if s.get('filled') is False or (s['kind'] in ('poly', 'path') and not s.get('closed', True)) else ''} z{s.get('z')}"
x, y = ({f"{s['id']}": s for s in X["representations"][scale]["geometry"][view]} for X in (A, B))
for k in sorted(set(x) | set(y)):
    if x.get(k) != y.get(k): print(f"   {k}: {tell(x.get(k))} -> {tell(y.get(k))}")
p, q = ({s["id"]: s for s in X["volumes"][scale]["body"]} for X in (A, B))
changed = [k for k in sorted(set(p) | set(q)) if p.get(k) != q.get(k)]
print(f"   body solids that differ: {', '.join(changed) or 'none'}")
print(f"   pose/rig the same: {A['rig'] == B['rig']}, dimensions {A['dimensions']} -> {B['dimensions']}")
