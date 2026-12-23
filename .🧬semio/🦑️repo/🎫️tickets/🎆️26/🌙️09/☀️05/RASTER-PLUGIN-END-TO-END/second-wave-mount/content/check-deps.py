import tomllib, os, sys
os.chdir("/private/tmp/r5")
P = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
def load(p):
    with open(p, "rb") as f: return tomllib.load(f)
ws_cache = {}
def workspace_of(manifest, m):
    d = os.path.dirname(manifest)
    w = m["package"].get("workspace")
    if w: return os.path.normpath(os.path.join(d, w, "Cargo.toml"))
    while d:
        d = os.path.dirname(d)
        c = os.path.join(d, "Cargo.toml") if d else "Cargo.toml"
        if os.path.exists(c) and "workspace" in load(c): return c
    return "Cargo.toml"
def deps(m):
    for k in ("dependencies", "dev-dependencies", "build-dependencies"):
        for n, v in m.get(k, {}).items(): yield k, n, v
    for t in m.get("target", {}).values():
        for n, v in t.get("dependencies", {}).items(): yield "dependencies", n, v
def check(manifest):
    m = load(manifest); w = workspace_of(manifest, m); ws = load(w)["workspace"]
    out = {}
    for kind, n, v in deps(m):
        if isinstance(v, dict) and v.get("workspace"):
            v = ws.get("dependencies", {}).get(n)
            if v is None: print("MISSING workspace dep", n, "for", manifest, "in", w); continue
            base = os.path.dirname(w)
        else: base = os.path.dirname(manifest)
        if isinstance(v, dict) and "path" in v:
            target = os.path.normpath(os.path.join(base, v["path"], "Cargo.toml"))
            if not os.path.exists(target): print("MISSING path", target, "for", manifest); continue
            out[n] = (kind, load(target)["package"]["name"])
        else: out[n] = (kind, v.get("package", n) if isinstance(v, dict) else n)
    return m, w, out
if __name__ == "__main__":
    n = 0
    for member in load(P + "/Cargo.toml")["workspace"]["members"]:
        check(os.path.join(P, member, "Cargo.toml")); n += 1
    for w in ("Cargo.toml", "🧰️framework/Cargo.toml"):
        base = os.path.dirname(w)
        for member in load(w)["workspace"]["members"]:
            p = os.path.join(base, member, "Cargo.toml")
            if "*" not in p:
                if os.path.exists(p): check(p); n += 1
                else: print("MISSING member", p)
    print("checked", n)
