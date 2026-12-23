"""🧩️ Finds framework and raster sources that import modules this checkout lacks, asks the fleet for them and places the verified bytes only where nothing exists."""
import base64, hashlib, json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ROOTS = ("🧰️framework", "✏️s", "🌎️hub")
SKIP = ("node_modules", "target", "dist", ".cache", "🗑️generated")
OUT = ("🧪", "🤖️generated", "🔮️oracle", ".test.", "\\u", "*")
IMPORT = re.compile(r'^\s*(?:import|export)\b[^;"\'`]*?(?:from\s*)?"(\.{1,2}/[^"?]+)"', re.M)
INCLUDE = re.compile(r'\binclude(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)')
MODULE = re.compile(r'^\s*#\[path\s*=\s*"([^"]+)"\]\s*\n?\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;', re.M)


def members():
    listed = re.search(r"(?ms)^members\s*=\s*\[(.*?)^\]", open("Cargo.toml", encoding="utf-8").read()).group(1)
    for member in re.findall(r'"([^"*]+)"', listed):
        manifest = member + "/Cargo.toml"
        if not os.path.exists(manifest):
            yield manifest
            continue
        library = re.search(r'(?ms)^\[lib\].*?^path\s*=\s*"([^"]+)"', open(manifest, encoding="utf-8").read())
        target = os.path.normpath(os.path.join(member, library.group(1))) if library else manifest
        if not os.path.exists(target):
            yield target


def crates():
    for root in ROOTS:
        for folder, folders, files in os.walk(root):
            folders[:] = [name for name in folders if name not in SKIP]
            if "Cargo.toml" not in files:
                continue
            text = open(os.path.join(folder, "Cargo.toml"), encoding="utf-8", errors="ignore").read()
            for path in re.findall(r'\{[^}\n]*\bpath\s*=\s*"([^"]+)"', text):
                target = os.path.normpath(os.path.join(folder, path, "Cargo.toml"))
                if not target.startswith("..") and not os.path.exists(target):
                    yield target, os.path.join(folder, "Cargo.toml")
            library = re.search(r'(?ms)^\[lib\].*?^path\s*=\s*"([^"]+)"', text)
            if library:
                target = os.path.normpath(os.path.join(folder, library.group(1)))
                if not os.path.exists(target):
                    yield target, os.path.join(folder, "Cargo.toml")


def gaps():
    missing = {path: "Cargo.toml" for path in members()} | dict(crates())
    for root in ROOTS:
        for folder, folders, files in os.walk(root):
            folders[:] = [name for name in folders if name not in SKIP]
            for name in files:
                path = os.path.join(folder, name)
                pattern = IMPORT if name.endswith((".ts", ".tsx")) else MODULE if name.endswith(".rs") else None
                if pattern is None or any(mark in path for mark in OUT):
                    continue
                try:
                    text = open(path, encoding="utf-8", errors="ignore").read()
                except OSError:
                    continue
                for match in [*pattern.finditer(text), *(INCLUDE.finditer(text) if name.endswith(".rs") else ())]:
                    target = os.path.normpath(os.path.join(folder, match.group(1)))
                    if any(mark in target for mark in OUT) or any(os.path.exists(target + end) for end in ("", ".ts", ".tsx", ".js", ".mjs", ".d.ts")):
                        continue
                    missing.setdefault(target, path)
    return missing


def ask(origin, paths):
    try:
        done = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=-", "--json"], input=json.dumps({"paths": paths}), capture_output=True, text=True, timeout=90, cwd=os.environ.get("MESH_FROM", "."))
        return origin, [row for row in json.loads(done.stdout)["result"]["rows"] if row.get("base64")]
    except Exception as error:
        return origin, type(error).__name__


def place(origin, row):
    data = base64.b64decode(row["base64"])
    if hashlib.sha256(data).hexdigest() != row["sha256"] or not row["path"].startswith(ROOTS):
        return False
    os.makedirs(os.path.dirname(row["path"]), exist_ok=True)
    try:
        with open(row["path"], "xb") as file:
            file.write(data)
    except FileExistsError:
        return False
    print("placed", origin, row["sha256"][:12], row["path"], flush=True)
    return True


origins = sys.argv[1:]
for _ in range(8):
    missing = gaps()
    paths = sorted(missing)
    placed = 0
    with ThreadPoolExecutor(8) as pool:
        answers = list(pool.map(lambda origin: ask(origin, paths[:240]), origins)) if paths else []
    found = {}
    for origin, rows in answers:
        if isinstance(rows, str):
            print("no answer", origin, rows)
            continue
        for row in rows:
            if row["path"] not in found or row["mtimeMs"] > found[row["path"]][1]["mtimeMs"]:
                found[row["path"]] = (origin, row)
    for origin, row in found.values():
        placed += place(origin, row)
    if not placed:
        break
for path, importer in sorted(missing.items()):
    print("still missing", path, "<-", importer[-70:])
