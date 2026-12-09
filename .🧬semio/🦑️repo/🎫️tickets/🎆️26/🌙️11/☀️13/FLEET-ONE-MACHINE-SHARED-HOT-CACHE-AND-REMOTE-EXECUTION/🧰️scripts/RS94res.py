import re, glob, os
def hunks(path):
    t = open(path, encoding="utf-8").read().split("\n")
    out = []; i = 0; n = 0
    while i < len(t):
        if t[i].startswith("<<<<<<< stage"):
            j = t.index("=======", i) if "=======" in t[i:] else None
            a = i + 1
            while t[a] != "=======": a += 1
            b = a + 1
            while not t[b].startswith(">>>>>>> live"): b += 1
            out.append((i, a, b)); i = b + 1
        else: i += 1
    return t, out
def resolve(path, fn):
    """fn(idx, stage_lines, live_lines) -> list of lines"""
    t, hs = hunks(path)
    res = []; last = 0
    for k, (i, a, b) in enumerate(hs):
        res += t[last:i]
        res += fn(k, t[i+1:a], t[a+1:b])
        last = b + 1
    res += t[last:]
    open(path, "w", encoding="utf-8").write("\n".join(res))
def show(path, width=3000):
    t, hs = hunks(path)
    for k,(i,a,b) in enumerate(hs):
        print("## hunk", k); print("-- stage"); [print(l[:width]) for l in t[i+1:a]]; print("-- live"); [print(l[:width]) for l in t[a+1:b]]
def find(sub):
    return glob.glob("**/*" + sub, recursive=True)
