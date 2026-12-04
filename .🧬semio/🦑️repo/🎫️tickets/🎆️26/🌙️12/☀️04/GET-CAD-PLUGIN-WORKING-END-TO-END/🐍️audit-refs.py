import os, re, sys, json
R = "/Users/ueli/Documents/semio"
roots = [os.path.join(R, "✏️s", "🧑‍💻dev", "📐️cad"), os.path.join(R, "✏️s", "🧑‍💻dev", "🎭️variants", "📐️cad"), os.path.join(R, "🌎️hub", "🧩️compositions", "📐️cad")]
out = []; stats = {}
def exists_ts(base):
    cands = [base]
    if base.endswith(".js"): cands.append(base[:-3] + ".ts"); cands.append(base[:-3] + ".tsx")
    if base.endswith(".mjs"): cands.append(base[:-4] + ".mts")
    for ext in (".ts", ".tsx", ".js", ".mjs", ".json", ".mts"): cands.append(base + ext)
    for ext in ("/index.ts", "/index.js", "/index.tsx"): cands.append(base + ext)
    return any(os.path.isfile(c) for c in cands)
def exists_path(p):
    return os.path.exists(p)
for root in roots:
    total = broken = 0
    for dp, dn, fn in os.walk(root):
        dn[:] = [d for d in dn if d not in ("node_modules", "target", "dist")]
        for f in fn:
            p = os.path.join(dp, f)
            rel = os.path.relpath(p, R)
            try: s = open(p, encoding="utf-8", errors="ignore").read()
            except: continue
            refs = []
            if f.endswith((".ts", ".tsx", ".js", ".mjs", ".mts")):
                for m in re.finditer(r"""(?:from\s+|import\s*\(\s*|import\s+|require\s*\(\s*|export\s+\*\s+from\s+)['"](\.{1,2}/[^'"]+)['"]""", s):
                    refs.append(("ts", m.group(1)))
                for m in re.finditer(r"""(?:readFileSync|readFile|existsSync|readdirSync|fileURLToPath|new URL)\s*\(\s*['"](\.{1,2}/[^'"]+)['"]""", s):
                    refs.append(("fs", m.group(1)))
                for ref in refs:
                    tgt = os.path.normpath(os.path.join(dp, ref[1]))
                    total += 1
                    ok = exists_ts(tgt) if ref[0] == "ts" else exists_path(tgt)
                    if not ok:
                        broken += 1; out.append(f"BROKEN[{ref[0]}] {rel} -> {ref[1]}")
            if f.endswith(".rs"):
                for m in re.finditer(r"""(?:include_str!|include_bytes!|include!)\(\s*"([^"]+)"\)""", s):
                    tgt = os.path.normpath(os.path.join(dp, m.group(1))); total += 1
                    if not exists_path(tgt): broken += 1; out.append(f"BROKEN[rs-include] {rel} -> {m.group(1)}")
                for m in re.finditer(r"""^\s*(?:pub\s+)?mod\s+([a-zA-Z0-9_]+)\s*;""", s, re.M):
                    n = m.group(1); total += 1
                    if not (os.path.isfile(os.path.join(dp, n + ".rs")) or os.path.isfile(os.path.join(dp, n, "mod.rs")) or os.path.isfile(os.path.join(dp, n, "lib.rs")) or os.path.isfile(os.path.join(dp, n, "main.rs")) or os.path.isfile(os.path.join(dp, n, "mod.rs"))):
                        # module may be path-attributed
                        if '#[path' not in s:
                            broken += 1; out.append(f"BROKEN[rs-mod] {rel} -> mod {n}")
            if f == "Cargo.toml" or f.endswith(".toml"):
                for m in re.finditer(r"""path\s*=\s*"([^"]+)\"""", s):
                    tgt = os.path.normpath(os.path.join(dp, m.group(1))); total += 1
                    if not os.path.exists(tgt): broken += 1; out.append(f"BROKEN[toml-path] {rel} -> {m.group(1)}")
            if f.endswith(".json"):
                try: d = json.loads(s)
                except Exception: continue
                def walk(x):
                    global total, broken
                    if isinstance(x, dict):
                        for k, v in x.items():
                            if isinstance(v, str) and (v.startswith("./") or v.startswith("../")) and k not in ("description",):
                                tgt = os.path.normpath(os.path.join(dp, v)); total += 1
                                if not os.path.exists(tgt): broken += 1; out.append(f"BROKEN[json {k}] {rel} -> {v}")
                            walk(v)
                    elif isinstance(x, list):
                        for v in x: walk(v)
                walk(d)
    stats[os.path.relpath(root, R)] = (total, broken)
out.insert(0, "## Stats (refs checked, broken)")
for k, v in stats.items(): out.insert(1, f"{k}: checked={v[0]} broken={v[1]}")
open(sys.argv[1], "w", encoding="utf-8").write("\n".join(out) + "\n")
print("done", len(out))
