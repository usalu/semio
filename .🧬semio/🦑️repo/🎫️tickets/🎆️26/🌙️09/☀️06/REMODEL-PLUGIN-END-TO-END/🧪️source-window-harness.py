from pathlib import Path
import json
import subprocess
import sys

root = Path(__file__).resolve().parent
rustc = sys.argv[1]
out = root / "🗑️generated/28/source-window-harness"
out.parent.mkdir(parents=True, exist_ok=True)
subprocess.run([rustc, "--edition=2021", "--crate-name", "source_window_harness", str(root / "🧪️source-window-harness.rs"), "-o", str(out)], check=True, timeout=12)
fixture = json.loads((root / "🧫️source-window.json").read_text())
for row in fixture["cases"]:
    end = min(row["end"], len(fixture["bytes"]))
    start, maximum = row["start"], row["max"]
    byte = fixture["bytes"][start] if start < end else -1
    exact = maximum if start + maximum <= end else -1
    length = min(maximum, max(0, end - start), fixture["page"] - start % fixture["page"])
    expected = [byte, exact, length if length else -1]
    actual = [int(value) for value in subprocess.check_output([str(out), str(row["end"]), str(start), str(maximum)], text=True).split()]
    assert actual == expected, (row, actual, expected)
print(len(fixture["cases"]), "source window vectors passed")
