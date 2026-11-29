"""🦴️ The drawn shapes and body solids of a person on bones whose id matches a pattern, compactly: bones.py <id> <scale> <regex of bone ids> prints per view the filled shapes (id, kind) and once the solids (id, kind) per bone."""
import glob, json, re, sys
name, scale, pat = sys.argv[1:4]
a = json.load(open(glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]))["asset"]
for v, shapes in a["representations"][scale]["geometry"].items():
    print(f"{v}: " + " ".join(f"{s['id']}@{s['bone']}[{s['kind'][:4]}{'/' + s['solid']['kind'][:3] + s['solid'].get('sweep', '') if s.get('solid') else ''}{'' if s.get('filled') else ',line'}{',' + s['role'][:3] if s['role'] != 'body' else ''}]" for s in shapes if re.search(pat, s["bone"])))
print("body: " + " ".join(f"{b['id']}@{b['bone']}[{b['kind'][:4]}{',slender' if b.get('slender') else ''}]" for b in a["volumes"][scale]["body"] if re.search(pat, b["bone"])))
