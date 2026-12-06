#!/usr/bin/env python3
"""📏️ Lists the crates of the repo-cli dependency closure whose build unit is over or within 3 percent of its source boundary.
@see 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts
"""
import importlib.util, json, os, re, sys
from pathlib import Path
root = Path(".").resolve()
spec = importlib.util.spec_from_file_location("audit", sys.argv[1]); a = importlib.util.module_from_spec(spec); spec.loader.exec_module(a)
def deps(manifest, ws):
    text = manifest.read_text(encoding="utf8"); out = []
    for sec in re.split(r"^\[", text, flags=re.M):
        head = sec.split("]", 1)[0]
        if not re.search(r"dependencies$", head): continue
        for line in sec.splitlines()[1:]:
            m = re.match(r'([\w-]+)\s*=\s*(.*)', line)
            if not m: continue
            v = m.group(2); p = re.search(r'path\s*=\s*"([^"]+)"', v)
            if p: out.append((manifest.parent / p.group(1) / "Cargo.toml").resolve())
            elif "workspace" in v and m.group(1) in ws: out.append(ws[m.group(1)])
    return out
ws = {}
rt = (root / "Cargo.toml").read_text(encoding="utf8")
sec = rt.split("[workspace.dependencies]", 1)[1].split("\n[", 1)[0] if "[workspace.dependencies]" in rt else ""
for line in sec.splitlines():
    m = re.match(r'([\w-]+)\s*=.*path\s*=\s*"([^"]+)"', line)
    if m: ws[m.group(1)] = (root / m.group(2) / "Cargo.toml").resolve()
start = (root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml").resolve()
seen, st = set(), [start]
while st:
    m = st.pop()
    if m in seen or not m.is_file(): continue
    seen.add(m); st += deps(m, ws)
cache = {}; rows = []
for m in sorted(seen):
    info = a.manifest_info(m)
    if info is None: continue
    for group, label, entry, test, feats in a.units_of(info):
        if test: continue
        files, size, _ = a.closure(str(entry), a.unit_cfg("macos", feats, test), cache)
        rows.append({"crate": info["name"], "manifest": os.path.relpath(m, root), "unit": label, "files": files, "bytes": size})
print(len(seen), "manifests", len(rows), "build units", file=sys.stderr)
json.dump(rows, sys.stdout, ensure_ascii=False)
