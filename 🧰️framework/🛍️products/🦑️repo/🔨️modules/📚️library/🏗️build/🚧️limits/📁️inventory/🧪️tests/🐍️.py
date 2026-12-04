"""🧪 Independently determines physical limit sources and applies the global budget."""
import json
import os
from pathlib import Path
import sys

root = Path(sys.argv[1]).resolve()
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
policy = json.loads(Path(sys.argv[3]).read_text(encoding="utf-8"))
excluded = set(policy["excludedSegments"])
manifest = policy["lock"]["manifest"]
selected = set()

def collect(path):
    if path.is_symlink() or path.resolve() != path:
        return
    relative = path.relative_to(root)
    if excluded.intersection(relative.parts):
        return
    if path.is_dir():
        with os.scandir(path) as entries:
            for entry in entries:
                if entry.is_dir(follow_symlinks=False) or entry.is_file(follow_symlinks=False):
                    collect(Path(entry.path))
    elif path.is_file() and (path.name == manifest or (
        path.name.endswith(tuple(policy["lines"]["extensions"]))
        and not path.name.endswith((".d.ts", ".d.mts"))
    )):
        selected.add(relative.as_posix())

for item in fixture["paths"]:
    relative = Path(item)
    if relative.is_absolute() or ".." in relative.parts:
        continue
    collect(root / relative)

sorted_paths = sorted(selected, key=lambda path: path.encode("utf-16-be"))
maximum = fixture["maximumFiles"] if len(sys.argv) == 4 else int(sys.argv[4])
accepted = sorted_paths[:maximum]
files = [file for file in accepted if Path(file).name != manifest]
manifests = [file for file in accepted if Path(file).name == manifest]
print(json.dumps({"files": files, "manifests": manifests, "truncated": len(selected) > maximum}))
