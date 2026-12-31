"""🧾 Check the native Photoshop admission vectors with a second implementation."""
import sys
from pathlib import Path

ticket = Path(__file__).parent
sys.path.insert(0, str(ticket / "🗑️generated" / "q"))
from psd_tools import PSDImage

fixtures = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures")
for name, expected in [("mounted-editable-synthetic.psd", 4), ("psb-rgb16-zip-composite.psb", 0)]:
    document = PSDImage.open(fixtures / name)
    records = document.low_level.layer_and_mask_information.layer_info
    count = abs(records.layer_count) if records is not None else 0
    if count != expected:
        raise SystemExit(f"{name} has {count} source records, expected {expected}")
    print(f"{name} has {count} source layer records")
