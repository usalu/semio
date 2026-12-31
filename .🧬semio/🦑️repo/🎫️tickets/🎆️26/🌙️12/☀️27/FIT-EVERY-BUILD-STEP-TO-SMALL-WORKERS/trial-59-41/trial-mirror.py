"""🪞️ A linked copy of live with a stage's text over it. Every file that the given tests load or start, directly or through others, by path or by the name of one of our packages, is a real copy, never a link: a link leads back to live, and the module behind it would read live's text instead of the stage's. The whole folder of every changed file and of every given test is real too, because a program started there (a Python check) finds its data by paths that reading cannot follow. Usage: trial-mirror.py <stage> <out> [test file]..."""
import collections, importlib.util, os, re, shutil, sys
sys.dont_write_bytecode = True; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")); from by_name import Names
spec_ = importlib.util.spec_from_file_location("gentle_copy", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "gentle-copy.py")); gentle = importlib.util.module_from_spec(spec_); spec_.loader.exec_module(gentle)
stage, out, *tests = sys.argv[1:]; L = "/Users/ueli/Documents/semio/"; T = stage + "/tree/"
JOIN = re.compile(r'(?:join|resolve)\(\s*import\.meta\.dir\s*,((?:\s*["\'][^"\'\n]+["\']\s*,?)+)\)'); PART = re.compile(r'["\']([^"\'\n]+)["\']')
def named(text):
    """Every path a source writes relative to itself: what it imports, and what it builds with `join(import.meta.dir, "..", "driver.ts")` to start as a program."""
    return re.findall(r'["\'](\.{1,2}/[^"\'\n]+)["\']', text) + ["/".join(PART.findall(m)) for m in JOIN.findall(text)]
source = lambda rel: T + rel if os.path.isfile(T + rel) else L + rel
mine = {os.path.relpath(os.path.join(a, f), T) for a, _, fs in os.walk(T) for f in fs if not f.startswith("._")}
names_ = Names(L, source); found = set(tests) | mine; queue = collections.deque(sorted(found))
while queue:
    rel = queue.popleft()
    if not rel.endswith((".ts", ".mjs", ".cjs", ".tsx")): continue
    try: text = open(source(rel), encoding="utf8").read()
    except OSError: continue
    for name in named(text):
        n = os.path.normpath(os.path.join(os.path.dirname(rel), name))
        if n not in found and not n.startswith("..") and os.path.isfile(source(n)): found.add(n); queue.append(n)
    for n in names_.named(text):
        if n not in found and os.path.isfile(source(n)): found.add(n); queue.append(n)
near = set()
for d in {os.path.dirname(rel) for rel in mine | set(tests)}:
    held = []
    for a, below, fs in os.walk(L + d):
        below[:] = [n for n in below if n not in ("node_modules", "target", "dist", ".cache", "🗑️generated") and not os.path.islink(os.path.join(a, n))]
        held += [os.path.relpath(os.path.join(a, f), L) for f in fs if not f.startswith("._")]
        if len(held) > 3000: print(f"note: {d} holds more than 3,000 files, what lies below it stays linked"); held = []; break
    near |= set(held)
if os.environ.get("MIRROR_SCHEMAS") == "1":  # 🧬️ the source authorizer refuses a schema folder that is a link: every one beside or above a copied file becomes real
    above = set()
    for rel in found:
        d = os.path.dirname(rel)
        while d not in above: above.add(d); d = os.path.dirname(d)
    for d in above - {""}:
        for base in (L + d + "/🧬️schema", T + d + "/🧬️schema"):
            near |= {os.path.relpath(os.path.join(a, f), L if base.startswith(L) else T) for a, _, fs in os.walk(base) for f in fs if not f.startswith("._")}
real = mine | found | near | {"package.json", "📋️project.json"}; folders = set()
for rel in real:
    d = os.path.dirname(rel)
    while d not in folders: folders.add(d); d = os.path.dirname(d)
# 🧹️ The old copy is only moved aside: clearing one costs far more system time than laying it, so copies-cleaner.py does it at a calm hour.
home = os.path.realpath(os.path.expanduser("~/.local/share/semio/bounded-mirrors")) + "/"
if os.path.isdir(out) and not os.path.islink(out) and os.path.realpath(out).startswith(home): os.rename(out, f"{home}.gone-{os.path.basename(out)}-{os.getpid()}")
else: shutil.rmtree(out, ignore_errors=True)
laying = gentle.laying(); lay = laying.__enter__()  # 🥢️ one copy is laid at a time on the whole machine, file by file with pauses, only while the sync breathes
os.makedirs(out)
copy = lay.file
for d in sorted(folders, key=len):
    lay.folder(os.path.join(out, d))
    names = set(os.listdir(L + d)) if os.path.isdir(L + d) else set()
    for n in names | {os.path.basename(r) for r in mine if os.path.dirname(r) == d}:
        r = os.path.join(d, n)
        if r in folders: continue
        o = os.path.join(out, r)
        if os.path.isfile(source(r)): copy(source(r), o)
        else: lay.link(L + r, o)
laying.__exit__(None, None, None)
print(f"copy: {lay.count} entries laid one by one, waited {lay.waited:.0f} s, {len(real)} of them needed ({len(mine)} of the stage), {len(folders)} folders")
