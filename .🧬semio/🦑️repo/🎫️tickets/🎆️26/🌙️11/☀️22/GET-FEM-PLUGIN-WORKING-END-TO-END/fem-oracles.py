"""🔬️ Regenerate and compare the FEM load and eigenvalue references with NumPy and SciPy."""

import json
import math
import subprocess
import sys
from pathlib import Path


def compare(actual, expected, path):
    if isinstance(expected, dict):
        assert actual.keys() == expected.keys(), path
        for key in expected:
            if key != "oracle":
                compare(actual[key], expected[key], f"{path}.{key}")
    elif isinstance(expected, list):
        assert len(actual) == len(expected), path
        for index, (value, wanted) in enumerate(zip(actual, expected)):
            compare(value, wanted, f"{path}[{index}]")
    elif isinstance(expected, float):
        assert math.isclose(actual, expected, rel_tol=1e-8, abs_tol=1e-10), (path, actual, expected)
    else:
        assert actual == expected, (path, actual, expected)


ticket = Path(__file__).resolve().parent
engine = ticket.parents[6] / "✏️s" / "🔨️modules" / "🏗️fem" / "⚙️engine"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
for name, script, fixture in (
    ("loads", "🧮️analyses/🧪️tests/🌡️loads-supports/🐍️.py", "🧮️analyses/🧪️tests/🧫️fixtures/🌡️loads-supports/🔣️.json"),
    ("eigen", "🔢️sparse/🧪️tests/🧫️fixtures/🌬️block-shift-invert/🐍️scipy.py", "🔢️sparse/🧪️tests/🧫️fixtures/🌬️block-shift-invert/🔣️.json"),
):
    output = generated / f"oracle-{name}.json"
    subprocess.run([sys.executable, "-B", engine / script, output], check=True)
    compare(json.loads(output.read_text(encoding="utf-8")), json.loads((engine / fixture).read_text(encoding="utf-8")), name)
    print(f"{name} matches the checked-in reference")
