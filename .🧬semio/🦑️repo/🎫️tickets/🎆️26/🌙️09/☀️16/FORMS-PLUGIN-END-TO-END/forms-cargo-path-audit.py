"""🔎 Traces declared local Cargo dependencies from the Forms guest manifest."""
from collections import deque
from pathlib import Path
import json
import sys
import tomllib

ROOT = Path.cwd().resolve()
KINDS = ("dependencies", "build-dependencies", "dev-dependencies")
RECORDS = {}

def read(path):
    if path not in RECORDS:
        with path.open("rb") as source:
            RECORDS[path] = tomllib.load(source)
    return RECORDS[path]

def workspace(manifest, document):
    explicit = document.get("package", {}).get("workspace")
    if explicit:
        return (manifest.parent / explicit / "Cargo.toml").resolve()
    for folder in manifest.parent.parents:
        candidate = folder / "Cargo.toml"
        if candidate.is_file() and "workspace" in read(candidate):
            return candidate
    return manifest

def paths(manifest, include_dev):
    document = read(manifest)
    inherited = workspace(manifest, document)
    sections = [document, *document.get("target", {}).values()]
    for section in sections:
        for kind in KINDS if include_dev else KINDS[:-1]:
            for name, spec in section.get(kind, {}).items():
                if not isinstance(spec, dict):
                    continue
                owner = manifest
                if spec.get("workspace"):
                    owner = inherited
                    spec = read(owner).get("workspace", {}).get("dependencies", {}).get(name, {})
                if isinstance(spec, dict) and "path" in spec:
                    yield name, (owner.parent / spec["path"] / "Cargo.toml").resolve()

def audit(entry, include_dev):
    visited = set()
    queue = deque([(entry, [])])
    context = {"glTF": [], "missing": []}
    while queue:
        path, parents = queue.popleft()
        if path in visited:
            continue
        visited.add(path)
        view = str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)
        if "🧊️gltf" in view:
            context["glTF"].append({"path": view, "chain": parents})
        if not path.is_file():
            context["missing"].append({"path": view, "chain": parents})
            continue
        for name, dependency in paths(path, include_dev):
            if dependency not in visited:
                queue.append((dependency, parents+[name]))
    return {"manifests":len(visited), **context}

entry = Path(sys.argv[1]).resolve()
for include_dev in (False, True):
    result = audit(entry, include_dev)
    print(json.dumps({"includesDev": include_dev, **result}, ensure_ascii=False))
