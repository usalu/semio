"""🎚️ Verify nested PSD channel vectors using psd-tools and Pillow."""
import json
from pathlib import Path
import sys

ticket = Path(__file__).parent
sys.path.insert(0, str(ticket / "🗑️generated/plane-proof"))
from psd_tools import PSDImage

source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd")
vectors = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🧪️tests/raw-plane-work.json")
law = json.loads(vectors.read_text())["nested"]
layer = PSDImage.open(source)
for index in law["path"]:
    layer = layer[index]
if not layer.has_mask():
    raise ValueError(f"{layer.name} has no editable mask")
for name, expected in law["planes"].items():
    channel = int(name)
    image = layer.mask.topil() if channel == -2 else layer.topil(channel=channel)
    actual = list(image.get_flattened_data())
    if actual != expected:
        raise ValueError(f"{layer.name} channel {channel}: got {actual}, expected {expected}")
    print(f"{layer.name} channel {channel}: {actual}")
