import os, sys
ROOT = "/private/tmp/r5"
P = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
X = P + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
E = X + "/✏️editor"
C = E + "/🎮️commands"
PX = "🧰️framework/🔨️modules/🔲️pixels"
SURF = "🧰️framework/🔨️modules/🗺️surface/🎨️paint"
FAILED = []
def path(p): return os.path.join(ROOT, p)
def read(p):
    with open(path(p), encoding="utf-8") as f: return f.read()
def write(p, s):
    with open(path(p), "w", encoding="utf-8") as f: f.write(s)
def rep(p, old, new, count=1):
    s = read(p); n = s.count(old)
    if n != count:
        FAILED.append((p, old[:160], n)); return False
    write(p, s.replace(old, new)); return True
def after(p, anchor, add, count=1): return rep(p, anchor, anchor + add, count)
def before(p, anchor, add, count=1): return rep(p, anchor, add + anchor, count)
def done():
    for p, old, n in FAILED: print("FAIL", p, "| found", n, "|", old.replace("\n", "\\n"))
    print("failed:", len(FAILED))
