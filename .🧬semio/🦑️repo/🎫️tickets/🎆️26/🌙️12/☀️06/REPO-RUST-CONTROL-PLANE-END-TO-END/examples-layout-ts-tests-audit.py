"""Audits the generated example TypeScript test leaves: keeps those whose unit has real assets and a matching leaf id, lists the rest (and deletes them with --delete)."""
import os, re, subprocess, sys
root, delete = sys.argv[1], "--delete" in sys.argv
out = subprocess.run(["grep", "-rl", "--include=🟦️.ts", "every asset ships real content", os.path.join(root, "✏️s")], capture_output=True, text=True).stdout.split("\n")
keep = drop = 0
for f in filter(None, out):
    rel = os.path.relpath(f, root)
    unit = rel[: rel.index("/🧪️tests/")]
    assets = os.path.join(root, unit, "🖼️assets")
    ok = os.path.isdir(assets)
    if ok:
        sizes = [os.path.getsize(os.path.join(c, n)) for c, _, ns in os.walk(assets) for n in ns]
        ok = bool(sizes) and all(s > 0 for s in sizes)
    text = open(f, encoding="utf8").read()
    m = re.search(r'expect\(ID\)\.toBe\("([^"]*)"\)', text)
    if ok and m:
        leaf = open(os.path.join(root, unit, "🟦️.ts"), encoding="utf8").read()
        ok = re.search(r"export const ID\s*=\s*['\"]" + re.escape(m.group(1)) + "['\"]", leaf) is not None
    if ok: keep += 1
    else:
        drop += 1
        print("drop", unit.replace("✏️s/🔌️plugins/", "")[:150])
        if delete: os.remove(f)
print("keep", keep, "drop", drop)
