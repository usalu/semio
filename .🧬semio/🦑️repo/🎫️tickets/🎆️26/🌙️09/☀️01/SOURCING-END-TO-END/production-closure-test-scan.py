import os, re, sys, collections
root = os.getcwd()
SKIP = {".git", "node_modules", ".cache", "target", "🗑️generated", ".🧬semio"}
mf = {}
for d, dn, fs in os.walk(root):
    dn[:] = [x for x in dn if x not in SKIP]
    if "Cargo.toml" in fs:
        mf[d] = os.path.join(d, "Cargo.toml")
def parse(path):
    sec = ""; name = ""; ws = None; deps = []; wsdeps = {}
    cur = None
    for line in open(path, encoding="utf-8", errors="replace"):
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        if s.startswith("["):
            sec = s
            m = re.match(r'\[(workspace\.dependencies|dependencies|build-dependencies|target\..*\.dependencies)\.([^\]]+)\]', s)
            cur = (m.group(1), m.group(2)) if m else None
            continue
        if sec == "[package]":
            if s.startswith("name"): name = s.split("=", 1)[1].strip().strip('"')
            if s.startswith("workspace"): ws = s.split("=", 1)[1].strip().strip('"')
        if cur and s.startswith("path"):
            p = re.search(r'"([^"]+)"', s).group(1)
            if cur[0] == "workspace.dependencies": wsdeps[cur[1]] = p
            else: deps.append((cur[1], p, False))
            continue
        if cur and s.startswith("workspace") and "true" in s and cur[0] != "workspace.dependencies":
            deps.append((cur[1], None, True))
        kind = None
        if sec == "[workspace.dependencies]": kind = "w"
        elif re.match(r'\[(build-)?dependencies\]$|\[target\..*\.dependencies\]$', sec): kind = "d"
        if kind:
            m = re.match(r'([A-Za-z0-9_-]+)\s*=\s*(.*)', s)
            if m:
                k, v = m.groups()
                pm = re.search(r'path\s*=\s*"([^"]+)"', v)
                if "optional = true" in v: continue
                if kind == "w":
                    if pm: wsdeps[k] = pm.group(1)
                else:
                    if pm: deps.append((k, pm.group(1), False))
                    elif "workspace" in v and "true" in v: deps.append((k, None, True))
    return name, ws, deps, wsdeps
info = {}
for d, p in mf.items():
    info[d] = parse(p)
byname = {v[0]: d for d, v in info.items() if v[0]}
def wsroot(d):
    n, ws, _, _ = info[d]
    return os.path.normpath(os.path.join(d, ws)) if ws else d
def resolve(d, k, p, w):
    if w:
        r = wsroot(d)
        if r in info and k in info[r][3]:
            return os.path.normpath(os.path.join(r, info[r][3][k]))
        return None
    return os.path.normpath(os.path.join(d, p))
start = sys.argv[1]
parent = {}
seen = {}; q = collections.deque([os.path.normpath(os.path.join(root, start))])
while q:
    d = q.popleft()
    if d in seen or d not in info: continue
    seen[d] = True
    for k, p, w in info[d][2]:
        t = resolve(d, k, p, w)
        if t:
            q.append(t)
            parent.setdefault(t, set()).add(d)
bad = []
for d in seen:
    n = info[d][0]
    if n.endswith("-tests") or "-tests-" in n or "/🧪️tests/" in d + "/" or n.endswith("-test-support"):
        bad.append((n, os.path.relpath(d, root)))
print("closure crates:", len(seen))
for n, d in sorted(bad):
    print(n, "\t", d)
    for pd in sorted(parent.get(os.path.join(root, d), [])): print("    <-", info[pd][0])
