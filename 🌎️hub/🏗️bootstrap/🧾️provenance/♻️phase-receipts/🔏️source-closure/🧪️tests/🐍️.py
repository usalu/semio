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

def digest(files, manifest, lockfile):
    root_text = files.get("Cargo.toml", "")
    seen, pending = set(), [manifest]
    while pending:
        path = pending.pop()
        folder = os.path.dirname(path)
        if folder in seen:
            continue
        seen.add(folder)
        for dep, rooted in deps(files[path], root_text):
            nxt = os.path.normpath(os.path.join("" if rooted else folder, dep, "Cargo.toml"))
            if nxt in files:
                pending.append(nxt)
    rows = {}
    for path, text in files.items():
        parts = path.split("/")
        if any(os.path.dirname(path) == f or os.path.dirname(path).startswith(f + "/") for f in seen) and not (set(parts[:-1]) & SKIPPED):
            rows[path] = sha(text)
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
CASES = [
    {"name": "gis", "manifest": "plugins/gis/Cargo.toml", "tree": TREE},
    {"name": "stdio", "manifest": "plugins/stdio/Cargo.toml", "tree": TREE},
    {"name": "gis-core-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "core/src/lib.rs": "core2\n"}},
    {"name": "stdio-core-edit", "manifest": "plugins/stdio/Cargo.toml", "tree": {**TREE, "core/src/lib.rs": "core2\n"}},
    {"name": "gis-other-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "other/src/lib.rs": "other2\n"}},
    {"name": "gis-lock-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "Cargo.lock": "lock-2\n"}},
    {"name": "gis-target-edit", "manifest": "plugins/gis/Cargo.toml", "tree": {**TREE, "plugins/gis/target/junk.rs": "changed\n"}},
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
    print(f"source-closure oracle: {len(rows)} cases ok")
