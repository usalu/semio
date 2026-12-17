"""Validate the neutral Stage overlay custody vectors by independent content maps."""
import hashlib
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("overlay-cache.json").read_bytes())
receipt = lambda files: {name: hashlib.sha256(text.encode()).hexdigest() for name, text in files.items()}
expected = receipt(fixture["expected"])
for case in fixture["cases"]:
    files = fixture["expected"] | case["changes"]
    seen = receipt({name: text for name, text in files.items() if text is not None})
    assert (expected == seen and "directory" not in case) == case["reuse"], case["name"]
print(f'Python matched {len(fixture["cases"])} overlay custody decisions')
