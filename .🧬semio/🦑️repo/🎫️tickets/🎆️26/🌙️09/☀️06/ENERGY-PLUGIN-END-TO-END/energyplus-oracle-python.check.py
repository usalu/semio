"""🔎️ Checks the actual Python oracle executable path against the shared platform vectors."""

import json
import runpy
from pathlib import Path, PurePosixPath, PureWindowsPath

ticket = Path(__file__).resolve().parent
repo = Path(__file__).resolve().parents[7]
owner = repo / "✏️s" / "🔌️plugins" / "🔋️energy" / "🔮️oracles" / "🏃️execution" / "🐍️.py"
binary_path = runpy.run_path(str(owner))["_energyplus_binary"]
cases = json.loads((ticket / "energyplus-oracle-platforms.json").read_text(encoding="utf-8"))

for case in cases:
    windows = case["style"] == "windows"
    root = PureWindowsPath("C:/repo") if windows else PurePosixPath("/repo")
    actual = binary_path(root, "nt" if windows else "posix")
    assert actual == root / "EnergyPlus" / case["binary"], (case["platform"], actual)
print(f"PASS: {len(cases)} Python oracle executable paths")
