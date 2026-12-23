import os, re
ROOT = "/Users/ueli/Documents/semio/✏️s/🔌️plugins"
TARGETS = {"🖍️drawing":"draw","📏️layout":"layout","🗒️note":"note","🌀️generation2d":"gen2d","🗺️gismap":"gismap","🖨️raster":"raster"}
leaves = []
for dp, dn, fn in os.walk(ROOT):
    if "/target/" in dp or "/🧪️tests" in dp or "🦀️.rs" not in fn: continue
    m = re.search(r"/🗿️artifacts/([^/]+)/🏅️standards/.*?/🚪️io/(📥️import|📤️export)/(🧩️deserializers|🧵️serializers)/🗿️artifacts/(.+)$", dp)
    if not m: continue
    art = m.group(1)
    if art not in TARGETS: continue
    leaves.append((TARGETS[art], "import" if m.group(2).startswith("📥") else "export", m.group(4), dp))
# index files per artifact root
def art_root(dp):
    return re.sub(r"(/🗿️artifacts/[^/]+).*", r"\1", dp)
for a in sorted(set(art_root(l[3]) for l in leaves)):
    pass
rs = {}
for dp, dn, fn in os.walk(ROOT):
    if "/target/" in dp: continue
    for f in fn:
        if f.endswith(".rs"):
            p = os.path.join(dp, f)
            rs[p] = open(p, encoding="utf-8", errors="ignore").read()
for art, kind, fmt, dp in sorted(leaves):
    root = art_root(dp)
    key = "🗿️artifacts/" + fmt + "/🦀️.rs"
    mounts = [p for p, t in rs.items() if p.startswith(root + "/") and "/🧪️tests" not in p and "/📦️packages/" not in p and not p.startswith(dp + "/") and fmt.split("/")[0] in t and (fmt in t or ("#[path" in t and key in t))]
    mount = [p for p in mounts if re.search(re.escape(fmt) + r"/[^\"]*🦀️\.rs\"", rs[p])]
    rel = os.path.relpath(dp, ROOT)
    files = sorted(os.listdir(dp))
    print(f"{art}\t{kind}\t{fmt}\tmounted={len(mount)}\tfiles={','.join(files)}\t{rel}")
