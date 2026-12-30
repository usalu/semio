"""🪞️ A linked copy of live with a stage's text over it. Every file that the given tests load, directly or through others, is a real copy, never a link: a link leads back to live, and the module behind it would read live's text instead of the stage's. Usage: trial-mirror.py <stage> <out> [test file]..."""
import collections, ctypes, os, re, shutil, sys
stage, out, *tests = sys.argv[1:]; L = "/Users/ueli/Documents/semio/"; T = stage + "/tree/"
source = lambda rel: T + rel if os.path.isfile(T + rel) else L + rel
mine = {os.path.relpath(os.path.join(a, f), T) for a, _, fs in os.walk(T) for f in fs if not f.startswith("._")}
found, queue = set(tests), collections.deque(tests)
while queue:
    rel = queue.popleft()
    if not rel.endswith((".ts", ".mjs", ".cjs", ".tsx")): continue
    try: text = open(source(rel), encoding="utf8").read()
    except OSError: continue
    for name in re.findall(r'["\'](\.{1,2}/[^"\'\n]+)["\']', text):
        n = os.path.normpath(os.path.join(os.path.dirname(rel), name))
        if n not in found and not n.startswith("..") and os.path.isfile(source(n)): found.add(n); queue.append(n)
real = mine | found | {"package.json", "📋️project.json"}; folders = set()
for rel in real:
    d = os.path.dirname(rel)
    while d not in folders: folders.add(d); d = os.path.dirname(d)
shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
try: clone = ctypes.CDLL(None, use_errno=True).clonefile
except AttributeError: clone = None
def copy(a, b):
    """An APFS clone: a file of its own that shares its blocks until somebody writes, so a mirror of 5,000 files costs about nothing; an ordinary copy where the volume cannot clone."""
    if clone is None or clone(os.fsencode(os.path.realpath(a)), os.fsencode(b), 0) != 0: shutil.copy(a, b)
for d in sorted(folders, key=len):
    os.makedirs(os.path.join(out, d), exist_ok=True)
    names = set(os.listdir(L + d)) if os.path.isdir(L + d) else set()
    for n in names | {os.path.basename(r) for r in mine if os.path.dirname(r) == d}:
        r = os.path.join(d, n)
        if r in folders: continue
        o = os.path.join(out, r)
        if os.path.isfile(source(r)) and (r in real or d): copy(source(r), o)
        else: os.symlink(L + r, o)
print(f"copy: {len(real)} files real ({len(mine)} of the stage), {len(folders)} folders")
