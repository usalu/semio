"""🐍️ Oracle of the native binary rules with the standard library only: the snapshot names of the targets and the sha256 vectors of the fixture (hashlib), the same file `🦀️.rs` plays."""
import hashlib, json, pathlib

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text())
for row in fixture["targets"]:
    name = f"bin/repo-{row['os']}-{row['arch']}" + (".exe" if row["os"] == "win32" else "")
    assert name == row["name"], (row, name)
for row in fixture["digests"]:
    assert hashlib.sha256(row["text"].encode()).hexdigest() == row["sha256"], row
print("native oracle: all vectors agree")
