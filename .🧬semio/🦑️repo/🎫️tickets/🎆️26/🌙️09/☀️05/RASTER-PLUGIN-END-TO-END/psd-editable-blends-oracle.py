"""🎨️ Compare the editable PSD blend-key fixture against psd-tools."""
import runpy
import sys
from pathlib import Path

ticket = Path(__file__).parent
constants = ticket / "🗑️generated" / "blend-deps" / "psd_tools" / "constants.py"
BlendMode = runpy.run_path(str(constants))["BlendMode"]

seen = set()
for line in Path(sys.argv[1]).read_text().splitlines():
    name, key, member = line.split("\t")
    assert name not in seen
    assert BlendMode[member].value == key.encode("ascii"), (name, member, key)
    seen.add(name)
assert len(seen) == 16
print(f"Verified {len(seen)} editable PSD blend keys with psd-tools.")
