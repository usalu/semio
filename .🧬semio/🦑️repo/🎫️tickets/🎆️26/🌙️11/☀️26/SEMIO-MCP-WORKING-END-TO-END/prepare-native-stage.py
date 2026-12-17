#!/usr/bin/env python3
"""🧭 Stage only the exact gateway/describe Cargo membership and audited facade edge."""
import hashlib
import json
from pathlib import Path
import re
import sys
import tomllib

root = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
stage_name = sys.argv[1] if len(sys.argv) == 2 else "native-stage"
if not re.fullmatch(r"native-stage(?:-[a-z0-9]+)?", stage_name):
    raise SystemExit("a named native ticket stage is required")
stage = ticket / "🗑️generated" / stage_name
gateway = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/Cargo.toml"
describe = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml"
facade = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/Cargo.toml"
root_manifest = root / "Cargo.toml"
raw_root = root_manifest.read_text()
raw_facade = facade.read_text()
new_facade, count = re.subn(r'^semio-framework-2d = \{[^\n]*\}\n', '', raw_facade, flags=re.M)
if count != 1:
    raise SystemExit("exact audited facade edge required")

def read(path):
    return tomllib.loads(new_facade if path == facade else path.read_text())

def owner(path, doc):
    explicit = doc.get("package", {}).get("workspace")
    if explicit:
        return (path.parent / explicit / "Cargo.toml").resolve()
    for parent in path.parents:
        candidate = parent / "Cargo.toml"
        if candidate.is_file() and "workspace" in read(candidate):
            return candidate
    raise ValueError(f"workspace missing: {path}")

queue = [gateway, describe]
seen = set(queue)
root_members = set()
missing = []
for path in queue:
    if not path.is_file():
        missing.append(str(path.relative_to(root)))
        continue
    doc = read(path)
    workspace = owner(path, doc)
    if workspace == root_manifest:
        root_members.add(path.parent.relative_to(root).as_posix())
    shared = read(workspace).get("workspace", {}).get("dependencies", {})
    for section in [doc, *doc.get("target", {}).values()]:
        for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
            for name, dependency in section.get(kind, {}).items():
                if not isinstance(dependency, dict):
                    continue
                base = path.parent
                if dependency.get("workspace"):
                    dependency = shared[name]
                    base = workspace.parent
                if not isinstance(dependency, dict) or "path" not in dependency:
                    continue
                child = (base / dependency["path"] / "Cargo.toml").resolve()
                if child not in seen:
                    seen.add(child)
                    queue.append(child)

members = "members = [\n" + "".join("    " + json.dumps(path, ensure_ascii=False) + ",\n" for path in sorted(root_members)) + "]"
new_root, count = re.subn(r"(?ms)^members = \[\n.*?^\]", lambda _: members, raw_root, count=1)
if count != 1:
    raise SystemExit("one root membership list required")
before = tomllib.loads(raw_root)
after = tomllib.loads(new_root)
before["workspace"]["members"] = after["workspace"]["members"]
if before != after:
    raise SystemExit("root non-membership metadata changed")
if root_manifest.read_text() != raw_root or facade.read_text() != raw_facade:
    raise SystemExit("staged manifest inputs changed during closure scan")
stage.mkdir(parents=True, exist_ok=True)
files = {root_manifest: new_root, facade: new_facade}
bases = {}
for path, value in files.items():
    relative = path.relative_to(root).as_posix()
    bases[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    output = stage / "tree" / relative
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(value)
(stage / "stage.json").write_text(json.dumps({"version":1,"id":stage_name,"lane":"agent","title":"Native Gateway Closure Probe","bases":bases,"deletes":[]}, ensure_ascii=False, indent=2)+"\n")
(stage.parent / f"{stage_name}-closure.json").write_text(json.dumps({"members":sorted(root_members),"missing":missing,"manifests":len(seen)}, ensure_ascii=False, indent=2)+"\n")
print(f"stage={stage} root_members={len(root_members)} manifests={len(seen)} missing={len(missing)}")
