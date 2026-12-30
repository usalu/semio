from pathlib import Path
import tomllib, re, json, sys
from functools import lru_cache
root = Path.cwd()
starts = {
    "editor": "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml",
    "trinity-component": "🌎️hub/🧩️compositions/🔱️trinity/🧩️component/📦️packages/🦀️rust/Cargo.toml",
    "surface-component": "🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust/Cargo.toml",
    "surface-browser": "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/Cargo.toml",
    "editor-browser": "🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/Cargo.toml",
    "node-graph-browser": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/Cargo.toml",
    "flow-wasm": "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/📦️packages/🦀️rust/Cargo.toml",
    "flow-browser": "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/Cargo.toml",
}
@lru_cache(maxsize=None)
def manifest(path):
    return tomllib.loads(path.read_text())
def workspace(path, data):
    rel = data.get("package", {}).get("workspace")
    if rel: return (path.parent / rel / "Cargo.toml").resolve()
    return next((d / "Cargo.toml" for d in path.parents if (d / "Cargo.toml").exists() and "workspace" in manifest(d / "Cargo.toml")), None)
def scan(name, start):
    queue = [root / start]; seen = set(); missing = []; sources = set(); unknown = []
    while queue:
        f = queue.pop().resolve()
        if f in seen: continue
        seen.add(f)
        if not f.is_file(): missing.append(("manifest", str(f), "")); continue
        try: d = manifest(f)
        except Exception as e: unknown.append((str(f), str(e))); continue
        w = workspace(f, d); wd = manifest(w).get("workspace", {}).get("dependencies", {}) if w and w.exists() else {}
        groups = [d.get("dependencies", {}), d.get("build-dependencies", {})]
        for target in d.get("target", {}).values(): groups += [target.get("dependencies", {}), target.get("build-dependencies", {})]
        for group in groups:
            for k, v in group.items():
                owner = f.parent
                if isinstance(v, dict) and v.get("workspace") is True: v, owner = wd.get(k), w.parent
                if isinstance(v, dict) and "path" in v: queue.append(owner / v["path"] / "Cargo.toml")
        targets = []
        lib = d.get("lib")
        if lib is not None: targets.append(lib.get("path", "src/lib.rs"))
        elif (f.parent / "src/lib.rs").exists(): targets.append("src/lib.rs")
        for target in d.get("bin", []): targets.append(target.get("path", "src/main.rs"))
        if "build" in d.get("package", {}) and isinstance(d["package"]["build"], str): targets.append(d["package"]["build"])
        elif (f.parent / "build.rs").exists(): targets.append("build.rs")
        files = [(f.parent / path).resolve() for path in targets]
        while files:
            src = files.pop()
            if src in sources: continue
            if not src.is_file(): missing.append(("target", str(src), str(f))); continue
            sources.add(src)
            text = src.read_text(errors="replace")
            pat = r"(?m)(?P<attrs>(?:^[ \t]*#\s*\[[^\n]*\]\s*)*)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?P<name>[A-Za-z_][A-Za-z_0-9]*)\s*;"
            for m in re.finditer(pat,text):
                attrs = m.group("attrs") or ""
                if re.search(r"cfg\s*\(\s*test\s*\)", attrs): continue
                path = re.search(r"#\s*\[path\s*=\s*\"([^\"]+)\"\]", attrs)
                if path: dest = (src.parent / path.group(1)).resolve()
                else:
                    base = src.parent if src.name in ("lib.rs", "main.rs", "mod.rs", "🦀️.rs") else src.parent / src.stem
                    a,b = base / (m.group("name") + ".rs"), base / m.group("name") / "mod.rs"
                    dest = a if a.exists() else b
                if not dest.is_file(): missing.append(("module", str(dest), str(src)))
                else: files.append(dest)
            for m in re.finditer(r"\b(include|include_str|include_bytes)!\s*\(\s*\"([^\"]+)\"\s*\)", text):
                dest = (src.parent / m.group(2)).resolve()
                if not dest.is_file(): missing.append((m.group(1), str(dest), str(src)))
                elif m.group(1) == "include": files.append(dest)
    return {"name": name, "manifests":len(seen), "sources":len(sources), "missing":sorted(set(missing)), "unknown":unknown}
for name in sys.argv[1:] or starts:
    print(json.dumps(scan(name, starts[name]), ensure_ascii=False))
