"""🪪️ Check selected production release bytes against their settled checkout and complete sealed source image."""
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
from verify_platform_source import source_materials

workspace, cut, expected, report = map(Path, sys.argv[1:])
workspace = workspace.resolve(strict=True)
cut = cut.resolve(strict=True)
requested = json.loads(expected.read_bytes())
absent = {name for name, digest in requested.items() if digest is None}
receipt, observed = source_materials(cut, {name: digest for name, digest in requested.items() if name not in absent})
with (cut / ".snapshot.rows").open("rb") as rows:
    listed = {row.rstrip(b"\n").split(b"\t")[1].decode("utf-8", errors="surrogateescape") for row in rows}
for name in absent:
    relative = Path(name)
    if relative.is_absolute() or ".." in relative.parts or name in listed or os.path.lexists(cut / relative):
        raise ValueError(f"Removed release material still exists or has an invalid path: {name}")
if Path(receipt["origin"]) != workspace:
    raise ValueError("Release snapshot origin must match the workspace")
report.write_text(json.dumps({"cut": str(cut), "receipt": receipt, "materials": observed, "absent": sorted(absent)}, ensure_ascii=False, indent=2) + "\n")
print(receipt["digest"], len(observed), "exact materials and", len(absent), "verified removals at", cut)
