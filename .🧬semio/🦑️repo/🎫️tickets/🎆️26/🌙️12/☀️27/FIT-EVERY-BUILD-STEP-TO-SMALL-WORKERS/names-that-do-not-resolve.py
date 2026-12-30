"""🔗️ Names a stage's text files import or pass on from a relative path that the target file does not export. Reads only; live is the ground, the stage lies over it. Usage: names-that-do-not-resolve.py <stage folder>"""
import json, os, re, sys
S = sys.argv[1]; L = os.path.expanduser("~/Documents/semio/"); d = json.load(open(S + "/stage.json")); gone = set(d.get("deletes", []))
def text(rel):
    if rel in gone: return None
    for root in (S + "/tree/", L):
        if os.path.isfile(root + rel): return open(root + rel, encoding="utf8", errors="replace").read()
clean = lambda t: re.sub(r"/\*.*?\*/", "", t, flags=re.S)
def exports(rel, seen=()):
    t = text(rel)
    if t is None or rel in seen: return None
    t = clean(t)
    if re.search(r"export\s*\*\s*from", t): return True
    return t
bad = files = 0
for rel in d["bases"]:
    if not rel.endswith((".ts", ".tsx", ".mjs")) or rel in gone: continue
    t = text(rel)
    if t is None: continue
    files += 1
    for kind, names, path in re.findall(r"^\s*(import|export)\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*[\"'](\.[^\"'?]+)[\"']", clean(t), re.M):
        target = os.path.normpath(os.path.join(os.path.dirname(rel), path))
        if not target.endswith((".ts", ".tsx", ".mjs")): continue
        e = exports(target)
        if e is None: bad += 1; print("NO FILE  ", rel, "->", target); continue
        if e is True: continue
        for n in names.split(","):
            n = re.sub(r"^type\s+", "", n.strip()).split(" as ")[0].strip()
            if n and n != "default" and not re.search(r"export\b[^;\n]*\b" + re.escape(n) + r"\b", e) and not re.search(r"export\s*(?:type\s*)?\{[^}]*\b" + re.escape(n) + r"\b", e) and not re.search(r"export\s+(?:const|let)\b[\s\S]*?\b" + re.escape(n) + r"\s*(?:=|:|\})", e): bad += 1; print("NO NAME  ", n, "|", rel, "->", target)
print(f"{files} files read, {bad} names or files do not resolve")
