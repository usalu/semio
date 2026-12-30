"""📚️ Lists local Rust library roots and expands each crate's own default features."""
import json
import os
from pathlib import Path
import sys
import tomllib

workspace = Path(sys.argv[1]).resolve()
ignored = {"node_modules", "dist", "target", "🗑️generated"}
entries = []
for zone in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, children, names in os.walk(workspace / zone):
        children[:] = [name for name in children if not name.startswith(".") and name not in ignored]
        if "Cargo.toml" not in names:
            continue
        base = Path(directory)
        manifest = tomllib.loads((base / "Cargo.toml").read_text())
        package = manifest.get("package")
        if not package:
            continue
        library = base / manifest.get("lib", {}).get("path", "src/lib.rs")
        if not library.is_file() and "lib" not in manifest:
            continue
        features = manifest.get("features", {})
        enabled = set()
        pending = list(features.get("default", ()))
        while pending:
            feature = pending.pop()
            if feature in enabled or feature.startswith("dep:") or "/" in feature:
                continue
            enabled.add(feature)
            pending.extend(features.get(feature, ()))
        if "default" in features:
            enabled.add("default")
        entries.append({
            "name": package["name"],
            "directory": str(base.relative_to(workspace)),
            "entry": str(library.resolve().relative_to(workspace)),
            "features": sorted(enabled),
        })
Path(sys.argv[2]).write_text(json.dumps(entries, ensure_ascii=False))
print(f"{len(entries)} library roots")
