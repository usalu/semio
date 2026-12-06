"""🪪️ Check selected production release bytes against their settled checkout and complete sealed source image."""
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
from verify_platform_source import source_materials

workspace, cut, expected, report = map(Path, sys.argv[1:])
workspace = workspace.resolve(strict=True)
cut = cut.resolve(strict=True)
requested = json.loads(expected.read_bytes())
receipt, observed = source_materials(cut, requested)
if Path(receipt["origin"]) != workspace:
    raise ValueError("Release snapshot origin must match the workspace")
report.write_text(json.dumps({"cut": str(cut), "receipt": receipt, "materials": observed}, ensure_ascii=False, indent=2) + "\n")
print(receipt["digest"], len(observed), "exact materials", "at", cut)
