"""Audit Cargo manifest path reachability without unifying dependency dev features."""
from collections import deque
from functools import lru_cache
from pathlib import Path
import tomllib

@lru_cache(maxsize=None)
def read(path):
    return tomllib.loads(path.read_text(encoding="utf-8"))

def workspace_of(manifest, data):
    explicit = data.get("package", {}).get("workspace")
    if explicit:
        return (manifest.parent / explicit / "Cargo.toml").resolve()
    for parent in manifest.parents:
        candidate = parent / "Cargo.toml"
        if candidate.is_file() and "workspace" in read(candidate):
            return candidate
    raise RuntimeError(manifest)

def dependencies(manifest, root):
    data = read(manifest)
    keys = ["dependencies", "build-dependencies"]
    if manifest == root:
        keys.append("dev-dependencies")
    for group in [data, *data.get("target", {}).values()]:
        for key in keys:
            for alias, decl in group.get(key, {}).items():
                if not isinstance(decl, dict):
                    continue
                owner = manifest
                if decl.get("workspace"):
                    owner = workspace_of(manifest, data)
                    decl = read(owner)["workspace"]["dependencies"][alias]
                if isinstance(decl, dict) and "path" in decl:
                    other = (owner.parent / decl["path"] / "Cargo.toml").resolve()
                    assert other.is_file(), (alias, other)
                    yield other

def local_graph(root):
    root = root.resolve()
    todo = deque([(root, ())])
    seen = set()
    paths = {}
    while todo:
        manifest, ancestors = todo.popleft()
        if manifest in seen:
            continue
        seen.add(manifest)
        name = read(manifest)["package"]["name"]
        path = (*ancestors, name)
        paths[name] = path
        todo.extend((dep, path) for dep in dependencies(manifest, root) if dep not in seen)
    return paths

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
mutations = base / "🧬️schema/🧬️mutations"
for manifest in (mutations/"📦️packages/🦀️rust/Cargo.toml",
                 mutations/"🧳️retained-store/📦️packages/🦀️rust/Cargo.toml"):
    graph = local_graph(manifest)
    root = read(manifest.resolve())["package"]["name"]
    print(root, len(graph), sum(name.startswith("semio-ui-") for name in graph))
    for name in ("semio-os-kernel", "semio-ui-viewport"):
        print(name, " -> ".join(graph.get(name, ())) or "unreachable")
