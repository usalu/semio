"""📏 Estimates source-boundary use (files, bytes) of every crate in a Cargo workspace: files under the lib root directory, excluding nested crate roots, plus include_str!/include! targets outside it."""
import os, re, sys, tomllib
ws = os.path.abspath(sys.argv[1]); maxf, maxb = 32, 262144
members = tomllib.load(open(os.path.join(ws, "Cargo.toml"), "rb"))["workspace"]["members"]
crates = {}
for m in members:
    man = os.path.join(ws, m, "Cargo.toml")
    if not os.path.exists(man): continue
    d = tomllib.load(open(man, "rb")); lib = d.get("lib", {}).get("path", "src/lib.rs")
    crates[d["package"]["name"]] = os.path.dirname(os.path.normpath(os.path.join(ws, m, lib)))
roots = set(crates.values())
inc = re.compile(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"')
rows = []
for name, root in crates.items():
    files = set()
    for dp, dn, fn in os.walk(root):
        dn[:] = [x for x in dn if os.path.join(dp, x) not in roots and x not in ("📦️packages", "target", "🗑️generated")]
        for f in fn:
            if f.endswith((".rs", ".json", ".pdf", ".txt", ".bin", ".png")): files.add(os.path.join(dp, f))
    for f in list(files):
        if f.endswith(".rs"):
            for t in inc.findall(open(f, errors="ignore").read()):
                p = os.path.normpath(os.path.join(os.path.dirname(f), t))
                if os.path.exists(p): files.add(p)
    b = sum(os.path.getsize(f) for f in files)
    rows.append((max(len(files)/maxf, b/maxb), name, len(files), b))
for r, n, f, b in sorted(rows, reverse=True)[:int(sys.argv[2]) if len(sys.argv) > 2 else 25]:
    print(f"{r:5.2f} {f:4d} files {b:8d} bytes {n}")
