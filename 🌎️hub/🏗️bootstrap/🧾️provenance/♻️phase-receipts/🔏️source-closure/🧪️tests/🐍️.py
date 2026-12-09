"""🔏️ Python oracle for the source closure digest: walks the fixture tree itself and recomputes the digest independently of the TypeScript owner.
Run `python3 🐍️.py` to verify, `python3 🐍️.py --write` to regenerate the fixture."""
import hashlib, json, os, re, sys

SKIPPED = {"target", "node_modules", ".git", "dist"}

def sha(data):
    return hashlib.sha256(data if isinstance(data, bytes) else data.encode()).hexdigest()

def deps(text, root_text):
    direct = re.findall(r'path\s*=\s*"([^"]+)"', text)
    inherited = re.findall(r'^\s*([A-Za-z0-9_-]+)\s*=\s*\{[^}\n]*workspace\s*=\s*true', text, re.M)
    unmatched = len(re.findall(r'workspace\s*=\s*true', text)) > len(inherited)
    rooted = [p for n, p in re.findall(r'^\s*([A-Za-z0-9_-]+)\s*=\s*\{[^}\n]*path\s*=\s*"([^"]+)"', root_text, re.M) if unmatched or n in inherited]
    return [(d, False) for d in direct] + [(d, True) for d in rooted]

REFERENCE = re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"\s*\)|#\[\s*path\s*=\s*"([^"]+)"\s*\]')

def digest(files, manifest, lockfile):
    root_text = files.get("Cargo.toml", "")
    seen, sources, pending = set(), set(), [manifest]
    while pending:
        path = pending.pop()
        folder = os.path.dirname(path)
        if folder in seen:
            continue
        seen.add(folder)
        for dep, rooted in deps(files[path], root_text):
            if not rooted:
                source = os.path.normpath(os.path.join(folder, dep))
                if source in files:
                    sources.add(os.path.dirname(source))
            nxt = os.path.normpath(os.path.join("" if rooted else folder, dep, "Cargo.toml"))
            if nxt in files:
                pending.append(nxt)
    roots = seen | sources
    rows = {}
    for path, text in files.items():
        parts = path.split("/")
        if any(os.path.dirname(path) == f or os.path.dirname(path).startswith(f + "/") for f in roots) and not (set(parts[:-1]) & SKIPPED):
            rows[path] = sha(text)
    pending = [p for p in rows if p.endswith(".rs")]
    while pending:
        path = pending.pop()
        for first, second in REFERENCE.findall(files[path]):
            target = os.path.normpath(os.path.join(os.path.dirname(path), first or second))
            if target in files and target not in rows:
                rows[target] = sha(files[target])
                if target.endswith(".rs"):
                    pending.append(target)
    ordered = sorted(rows.items(), key=lambda row: row[0].encode())
    lock = sha(files[lockfile]) if lockfile in files else "absent"
    return sha(json.dumps({"lock": lock, "files": [list(r) for r in ordered]}, separators=(",", ":"), ensure_ascii=False))

TREE = {
    "Cargo.toml": '[workspace]\nmembers = []\n[workspace.dependencies]\nsemio-core = { path = "core" }\nsemio-other = { path = "other" }\n',
    "Cargo.lock": "lock-1\n",
    "plugins/gis/Cargo.toml": '[dependencies]\nsemio-core = { workspace = true }\nlocal = { path = "../local" }\n',
    "plugins/gis/src/lib.rs": "gis\n",
    "plugins/gis/target/junk.rs": "ignored\n",
    "plugins/local/Cargo.toml": "[dependencies]\n",
    "plugins/local/src/lib.rs": "local\n",
    "plugins/stdio/Cargo.toml": "[dependencies]\n",
    "plugins/stdio/src/lib.rs": "stdio\n",
    "core/Cargo.toml": "[dependencies]\n",
    "core/src/lib.rs": "core\n",
    "other/Cargo.toml": "[dependencies]\n",
    "other/src/lib.rs": "other\n",
}
GEN = {
    **TREE,
    "plugins/gen/pkg/Cargo.toml": '[package]\nname = "g"\n[lib]\npath = "../lib.rs"\n[dependencies]\n',
    "plugins/gen/lib.rs": 'const A: &str = include_str!("schema/data.json");\nconst B: &[u8] = include_bytes!("../../shared/blob.bin");\n#[path = "../../shared/mounted.rs"]\nmod mounted;\n',
    "plugins/gen/schema/data.json": "{}\n",
    "shared/blob.bin": "blob\n",
    "shared/mounted.rs": 'const C: &str = include_str!("deep/more.txt");\n',
    "shared/deep/more.txt": "more\n",
    "shared/unrelated.txt": "unrelated\n",
}
CASES = [
    {"name": "gis", "manifest": "plugins/gis/Cargo.toml", "tree": TREE},
    {"name": "stdio", "manifest": "plugins/stdio/Cargo.toml", "tree": TREE},
    {"name": "gis-core-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "core/src/lib.rs": "core2\n"}},
    {"name": "stdio-core-edit", "manifest": "plugins/stdio/Cargo.toml", "tree": {**TREE, "core/src/lib.rs": "core2\n"}},
    {"name": "gis-other-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "other/src/lib.rs": "other2\n"}},
    {"name": "gis-lock-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "Cargo.lock": "lock-2\n"}},
    {"name": "gis-target-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "plugins/gis/target/junk.rs": "changed\n"}},
    {"name": "gen", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": GEN},
    {"name": "gen-lib-edit", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": {**GEN, "plugins/gen/lib.rs": GEN["plugins/gen/lib.rs"] + "// edit\n"}},
    {"name": "gen-schema-edit", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": {**GEN, "plugins/gen/schema/data.json": "{\"scriptProvidersEnvironment\":1}\n"}},
    {"name": "gen-included-bytes-edit", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": {**GEN, "shared/blob.bin": "blob2\n"}},
    {"name": "gen-mounted-edit", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": {**GEN, "shared/mounted.rs": GEN["shared/mounted.rs"] + "// edit\n"}},
    {"name": "gen-nested-include-edit", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": {**GEN, "shared/deep/more.txt": "more2\n"}},
    {"name": "gen-unreferenced-edit", "manifest": "plugins/gen/pkg/Cargo.toml", "tree": {**GEN, "shared/unrelated.txt": "changed\n"}},
]

def build():
    return [{**c, "lockfile": "Cargo.lock", "digest": digest(c["tree"], c["manifest"], "Cargo.lock")} for c in CASES]

if __name__ == "__main__":
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧫️fixtures", "🔣️.json")
    rows = build()
    if "--write" in sys.argv:
        open(path, "w", encoding="utf-8").write(json.dumps(rows, indent=1, ensure_ascii=False) + "\n")
    elif json.load(open(path, encoding="utf-8")) != rows:
        sys.exit("source closure fixture differs from the oracle")
    d = {r["name"]: r["digest"] for r in rows}
    assert d["gis"] != d["gis-core-edit"] and d["stdio"] == d["stdio-core-edit"] and d["gis"] == d["gis-other-edit"] == d["gis-target-edit"] and d["gis"] != d["gis-lock-edit"]
    for edit in ("lib-edit", "schema-edit", "included-bytes-edit", "mounted-edit", "nested-include-edit"):
        assert d["gen"] != d["gen-" + edit], edit
    assert d["gen"] == d["gen-unreferenced-edit"]
    print(f"source-closure oracle: {len(rows)} cases ok")
