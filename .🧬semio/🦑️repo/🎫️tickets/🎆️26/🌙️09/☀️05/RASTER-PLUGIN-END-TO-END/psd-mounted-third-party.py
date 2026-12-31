"""🖼️ Verify the mounted Photoshop fixture with the independent PSD reader and compositor."""
import json
import runpy
import sys
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
sys.path.insert(0, str(generated / "p"))
from psd_tools import PSDImage

specification = json.loads((ticket / "psd-mounted-acceptance.json").read_text())
fixture_directory = generated / "edit-psd-independent"
sys.argv = [str(ticket / "psd-mounted-input.py"), str(fixture_directory)]
runpy.run_path(sys.argv[0], run_name="__main__")

document = PSDImage.open(fixture_directory / "psd-mounted-acceptance.psd")
assert document.size == (specification["width"], specification["height"])
base, group = document
assert (base.name, group.name) == (specification["base"]["name"], specification["group"])
assert group.is_group() and not base.is_group()
top, = group
assert top.name == specification["layer"]["name"] and top.has_mask()
assert top.opacity == specification["layer"]["opacity"]
assert top.mask.topil().tobytes() == bytes(specification["layer"]["mask"])
assert document.composite(force=True).convert("RGBA").tobytes() == bytes(specification["initialRgba"])
top.visible = False
assert document.composite(force=True).convert("RGBA").tobytes() == bytes(specification["editedRgba"])
print("Third-party PSD reader confirmed editable group, mask, and exact pixels before and after hiding")
