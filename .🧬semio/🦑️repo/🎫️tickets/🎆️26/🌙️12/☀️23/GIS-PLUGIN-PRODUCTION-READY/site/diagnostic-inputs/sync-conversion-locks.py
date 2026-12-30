"""🧾️ Synchronizes only the resolved local edges changed by the conversion authority."""
from pathlib import Path
import copy
import os
import sys
import tomllib

prefix = "semio-s-artifact-stdio-"
expanded = {
    "semio-brep-import": ("dwg-snapshot",),
    "semio-brep-export": ("dwg-snapshot",),
    "semio-cad-import": ("dwg-read",),
    "semio-cad-export": ("dwg-write",),
    "semio-document-import": ("exchange-document", "html-snapshot"),
    "semio-document-export": ("exchange-document", "html-snapshot"),
    "semio-drawing-export": ("dwg-snapshot-objects", "dwg-snapshot-objects-entities"),
    "semio-mesh-import": ("dxf",),
    "semio-mesh-export": ("dxf",),
    "semio-presentation-import": ("exchange-deck",),
    "semio-presentation-export": ("exchange-deck",),
    "semio-value-import": ("exchange-table", "html-snapshot", "tsv-snapshot", "xlsx-base-model"),
    "semio-value-export": ("exchange-table", "html-snapshot", "tsv-snapshot", "xlsx-base-model"),
}
removed = {"semio-drawing-export": ("png", "svg", "xml")}
names = {prefix + name for name in expanded}
scopes = []
for current, dirs, files in os.walk(Path.cwd()):
    dirs[:] = [name for name in dirs if not name.startswith(".") and name not in ("target", "node_modules", "🤖️generated")]
    if "Cargo.lock" in files:
        scopes.append(Path(current).relative_to(Path.cwd()) / "Cargo.lock")

plan, held = {}, {}
for path in sorted(scopes):
    before = path.read_text(encoding="utf-8")
    if not any(f'name = "{name}"' in before for name in names):
        continue
    expected = tomllib.loads(before)
    by_name = {row["name"]: row for row in expected["package"] if "source" not in row}
    blocks = before.split("[[package]]")
    indices = {block.split('"', 2)[1]: index for index, block in enumerate(blocks) if block.startswith('\nname = "')}
    count = 0
    for suffix, dependencies in expanded.items():
        name = prefix + suffix
        if name not in by_name:
            continue
        additions = {prefix + edge for edge in dependencies}
        if missing := additions - by_name.keys():
            held.setdefault(str(path), []).append((name, sorted(missing)))
            continue
        record = by_name[name]
        old = record.get("dependencies", [])
        drops = {prefix + edge for edge in removed.get(suffix, ())}
        assert not any(edge.startswith(tuple(target + " " for target in additions | drops)) for edge in old)
        new = sorted((set(old) | additions) - drops)
        if new == old:
            continue
        i = indices[name]
        assert blocks[i].startswith(f'\nname = "{name}"\nversion = "{record["version"]}"\n')
        start = blocks[i].index("dependencies = [\n")
        end = blocks[i].index("]\n", start) + len("]\n")
        lines = "".join(f' "{edge}",\n' for edge in new)
        blocks[i] = blocks[i][:start] + "dependencies = [\n" + lines + "]\n" + blocks[i][end:]
        record["dependencies"] = new
        count += 1
    if count:
        after = "[[package]]".join(blocks)
        assert tomllib.loads(after) == expected
        plan[path] = before, after, count

for path, entries in held.items():
    print("requires full dependency resolution", path, entries)
if len(sys.argv) > 1 and sys.argv[1] == "--apply":
    assert not held, "Lock changes would require adding package records"
    for path, (before, _, _) in plan.items():
        assert path.read_text(encoding="utf-8") == before, path
    for path, (_, after, _) in plan.items():
        path.write_text(after, encoding="utf-8")
for path, (_, _, count) in plan.items():
    print(count, path)
print(f"Targeted {sum(count for _, _, count in plan.values())} records across {len(plan)} lockfiles")
