import os, re, sys
ROOT = "/Users/ueli/Documents/semio"
roots = sys.argv[1:] or [ROOT + "/🧰️framework"]
def closure(root_file):
    seen, stack = {}, [root_file]
    while stack:
        f = stack.pop()
        if f in seen or not os.path.isfile(f):
            continue
        s = open(f, encoding="utf8", errors="replace").read()
        seen[f] = s
        for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]', s):
            if re.search(r'#\[cfg\(test\)\]\s*$', s[:m.start()].rstrip()[-40:]) or re.search(r'#\[cfg\(test\)\]\s*#\[path[^\]]*\]\s*$', s[:m.end()][-120:]):
                continue
            stack.append(os.path.normpath(os.path.join(os.path.dirname(f), m.group(1))))
        for m in re.finditer(r'^\s*(?:pub\s+)?mod\s+([a-z_0-9]+)\s*;', s, re.M):
            pre = s[:m.start()].rstrip().split("\n")[-1]
            if "#[path" in pre:
                continue
            for c in (os.path.join(os.path.dirname(f), m.group(1) + ".rs"), os.path.join(os.path.dirname(f), m.group(1), "mod.rs")):
                stack.append(c)
    return seen
rows = []
for r in roots:
    for dp, dn, fn in os.walk(r):
        dn[:] = [d for d in dn if d not in ("node_modules", ".cache", "target")]
        if "Cargo.toml" not in fn:
            continue
        t = open(os.path.join(dp, "Cargo.toml"), encoding="utf8").read()
        if "[package]" not in t:
            continue
        name = re.search(r'^name = "([^"]+)"', t, re.M)
        lib = re.search(r'\[lib\][^\[]*?path = "([^"]+)"', t, re.S)
        if not name or not lib:
            continue
        mb = re.search(r'maxSourceBytes = (\d+)', t); mf = re.search(r'maxSourceFiles = (\d+)', t); ml = re.search(r'maxActiveLines = (\d+)', t)
        mb, mf, ml = int(mb.group(1)) if mb else 262144, int(mf.group(1)) if mf else 32, int(ml.group(1)) if ml else 4000
        c = closure(os.path.normpath(os.path.join(dp, lib.group(1))))
        b = sum(len(s.encode()) for s in c.values()); n = len(c)
        a = sum(1 for s in c.values() for l in s.split("\n") if l.strip() and not l.strip().startswith("//"))
        rows.append((max(b / mb, n / mf, a / ml), name.group(1), b, mb, n, mf, a, ml))
for x in sorted(rows, reverse=True)[:25]:
    print("%.3f %s bytes %d/%d files %d/%d lines %d/%d" % x)
