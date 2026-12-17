"""🔎 Trace local Cargo dependencies from one genuine product manifest."""
import argparse
from functools import cache
import json
from pathlib import Path
import tomllib


ROOT = Path.cwd()


@cache
def read(path):
    """📦 Read an authored manifest without running build code."""
    return tomllib.loads(path.read_text())


def workspace(path, manifest):
    """🧭 Resolve explicit and nearest workspace owners."""
    owner = manifest.get("package", {}).get("workspace")
    if owner:
        return (path.parent / owner / "Cargo.toml").resolve()
    if "workspace" in manifest:
        return path
    for parent in path.parents:
        candidate = parent / "Cargo.toml"
        if candidate != path and candidate.is_file() and "workspace" in read(candidate):
            return candidate
    return path


def dependencies(manifest, include_dev):
    """🧩 Visit all dependency declarations, including feature-gated and test declarations."""
    for owner in [manifest, *manifest.get("target", {}).values()]:
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            if kind == "dev-dependencies" and not include_dev:
                continue
            yield from owner.get(kind, {}).items()


def trace(entry, include_dev, chain_names, include_members=False):
    """🔗 Retain actual parent chains for each local manifest dependency."""
    queue = [entry]
    caller = {entry: None}
    missing = []
    records = []
    incoming = {}
    for path in queue:
        if not path.is_file():
            missing.append(path)
            continue
        manifest = read(path)
        owner = workspace(path, manifest)
        shared = read(owner).get("workspace", {}).get("dependencies", {})
        records.append({"package": manifest.get("package", {}).get("name"), "manifest": str(path.relative_to(ROOT))})
        if include_members and path == entry:
            for pattern in manifest.get("workspace", {}).get("members", []):
                matches = list(path.parent.glob(pattern))
                for directory in matches or [path.parent / pattern]:
                    member = (directory / "Cargo.toml").resolve()
                    if member not in caller:
                        caller[member] = path
                        queue.append(member)
        for name, spec in dependencies(manifest, include_dev):
            if not isinstance(spec, dict):
                continue
            directory = path.parent
            if spec.get("workspace"):
                spec = shared[name]
                directory = owner.parent
            if not isinstance(spec, dict) or "path" not in spec:
                continue
            candidate = (directory / spec["path"] / "Cargo.toml").resolve()
            incoming.setdefault(candidate, set()).add(path)
            if candidate not in caller:
                caller[candidate] = path
                queue.append(candidate)

    def chain(path):
        """📍 Return the path by which the missing dependency was reached."""
        chain = []
        while path is not None:
            chain.insert(0, str(path.relative_to(ROOT)))
            path = caller[path]
        return chain

    chains = {
        row["package"]: chain(ROOT / row["manifest"])
        for row in records if row["package"] in chain_names
    }
    owners = {
        row["package"]: sorted(str(path.relative_to(ROOT)) for path in incoming.get(ROOT / row["manifest"], set()))
        for row in records if row["package"] in chain_names
    }
    return {"manifests": records, "missing": [chain(path) for path in missing], "chains": chains, "incoming": owners}


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("entry", type=Path)
parser.add_argument("--dev", action="store_true")
parser.add_argument("--workspace-members", action="store_true")
parser.add_argument("--chain", action="append", default=[])
args = parser.parse_args()
print(json.dumps(trace(args.entry.resolve(), args.dev, args.chain, args.workspace_members), ensure_ascii=False, indent=2))
