"""🔎️ Reports missing local Cargo manifests reachable from the captured browser package inventory."""

import json
from pathlib import Path
import sys
import tomllib

workspace = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd()
inventory = json.loads(Path(__file__).with_name("native-closure-roots.json").read_text())
seeds = {workspace / item["manifest"] / "Cargo.toml" for item in inventory}
seeds.add(workspace / "🌎️hub" / "Cargo.toml")
seen = set()
missing = {}
invalid = []


def dependency_tables(value):
    """🧭️ Enumerates authored Cargo dependency sections and their target variants."""
    for section in ("dependencies", "dev-dependencies", "build-dependencies"):
        yield value.get(section, {})
    for target in value.get("target", {}).values():
        yield from dependency_tables(target)
    root = value.get("workspace")
    if root is not None:
        yield root.get("dependencies", {})


pending = [(path, None) for path in sorted(seeds)]
while pending:
    manifest, owner = pending.pop()
    manifest = manifest.resolve()
    if not manifest.is_relative_to(workspace):
        invalid.append({"manifest": str(manifest), "error": "path escapes workspace"})
        continue
    if not manifest.is_file():
        missing.setdefault(manifest, set()).add(owner)
        continue
    if manifest in seen:
        continue
    seen.add(manifest)
    try:
        with manifest.open("rb") as stream:
            value = tomllib.load(stream)
    except (OSError, ValueError) as error:
        invalid.append({"manifest": str(manifest.relative_to(workspace)), "error": str(error)})
        continue
    for table in dependency_tables(value):
        for name, dependency in table.items():
            if isinstance(dependency, dict) and isinstance(dependency.get("path"), str):
                target = manifest.parent / dependency["path"] / "Cargo.toml"
                pending.append((target, (str(manifest.relative_to(workspace)), name)))

result = [
    {
        "manifest": str(path.relative_to(workspace)),
        "owners": [dict(manifest=owner, dependency=name) for owner, name in sorted(v for v in owners if v)],
        "historicalRootMissing": None in owners,
    }
    for path, owners in sorted(missing.items())
]
print(json.dumps({"visited": len(seen), "missing": result, "invalid": invalid}, ensure_ascii=False, indent=2))
sys.exit(bool(result or invalid))
