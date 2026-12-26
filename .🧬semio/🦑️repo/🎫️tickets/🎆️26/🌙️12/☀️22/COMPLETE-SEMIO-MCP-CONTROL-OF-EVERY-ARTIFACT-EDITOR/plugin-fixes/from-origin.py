"""📡️ Compares a peer's copy (read-only mesh verb) with a local tree: from-origin.py <origin> <tree> <out> <folder>…; fetched files that differ land under <out>."""
import base64, hashlib, json, os, pathlib, re, subprocess, sys

origin, tree, out = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])

def walk(value):
    if isinstance(value, dict):
        if "path" in value:
            yield value
        else:
            for child in value.values():
                yield from walk(child)
    elif isinstance(value, list):
        for child in value:
            yield from walk(child)

def read(paths):
    run = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": paths}, ensure_ascii=False), "--json"], capture_output=True, text=True, timeout=120)
    try:
        return list(walk(json.loads(run.stdout)))
    except ValueError:
        return []

queue = []
for folder in sys.argv[4:]:
    for path in (tree / folder).rglob("*"):
        if path.is_file() and (path.suffix == ".rs" or path.name == "Cargo.toml") and "target" not in path.parts:
            queue.append(path.relative_to(tree).as_posix())
seen = set()
while queue:
    batch, queue = queue[:20], queue[20:]
    batch = [p for p in batch if p not in seen]
    seen.update(batch)
    got = {}
    for entry in read(batch) if batch else []:
        for value in entry.values():
            if isinstance(value, str):
                try:
                    content = base64.b64decode(value, validate=True)
                except Exception:
                    continue
                if hashlib.sha256(content).hexdigest() == entry.get("sha256"):
                    got[entry["path"]] = content
    for path in batch:
        content = got.get(path)
        if content is None:
            print("NONE", path)
            continue
        local = tree / path
        if local.is_file() and local.read_bytes() == content:
            continue
        print("differs" if local.is_file() else "absent", path)
        target = out / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content)
        if path.endswith(".rs"):
            for mount in re.findall(r'#\[path\s*=\s*"([^"]+\.rs)"\]', content.decode(errors="replace")):
                child = os.path.normpath(os.path.join(os.path.dirname(path), mount))
                if child not in seen:
                    queue.append(child)
print("compared", len(seen))
