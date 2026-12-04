"""🪪️ Check selected production release bytes against their settled checkout and complete sealed source image."""
from hashlib import sha256
import json
from pathlib import Path
import sys

workspace, cut, expected, report = map(Path, sys.argv[1:])
workspace = workspace.resolve(strict=True)
cut = cut.resolve(strict=True)
receipt = json.loads((cut / ".snapshot.json").read_bytes())
image = (cut / ".snapshot.rows").read_bytes()
digest = sha256(image).hexdigest()
if Path(receipt["origin"]) != workspace or digest != receipt["digest"] or cut.name != digest[:12]:
    raise ValueError("Release snapshot directory, origin, receipt and rows must agree")
requested = json.loads(expected.read_bytes())
observed = {}
for row in image.splitlines():
    fields = row.split(b"\t")
    if len(fields) < 3 or fields[0] != b"f":
        continue
    name = fields[1].decode("utf-8", errors="surrogateescape")
    if name not in requested:
        continue
    name_path = Path(name)
    if name_path.is_absolute() or ".." in name_path.parts or name in observed:
        raise ValueError(f"Unambiguous checkout-relative release material required: {name}")
    file = cut / name_path
    if not file.is_file() or file.resolve(strict=True) != file:
        raise ValueError(f"Physical release material required: {name}")
    observed[name] = sha256(file.read_bytes()).hexdigest()
    if observed[name] != requested[name] or observed[name] != fields[2].decode("ascii"):
        raise ValueError(f"Release material differs from settled source or sealed rows: {name}")
if not requested or observed != requested:
    raise ValueError(f"Selected release materials missing: {sorted(requested.keys() - observed.keys())}")
report.write_text(json.dumps({"cut": str(cut), "receipt": receipt, "materials": observed}, ensure_ascii=False, indent=2) + "\n")
print(digest, len(observed), "exact materials", "at", cut)
