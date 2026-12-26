"""🕰️ Installs the law of a head of an unknown fold version beside the other history head laws; it uses nothing that only one head
layout has, so it runs on a tree before and after the fold version changed. `--root <tree>`; a second run writes nothing."""
import json, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
folder = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/📇️history-head"
suite, fixture = folder / "🦀️.rs", folder / "🔣️.json"
text = suite.read_text()
if "a_head_of_an_unknown_fold_version" not in text:
    anchor = "/// 📇️ Opening a saved pair by its head equals"
    assert text.count(anchor) == 1
    suite.write_text(text.replace(anchor, (pathlib.Path(__file__).parent / "law.rs").read_text() + anchor))
rows = json.loads(fixture.read_text())
if "unknownVersions" not in rows:
    source = fixture.read_text().rstrip()
    assert source.endswith("}")
    fixture.write_text(source[:-1].rstrip() + ',\n  "unknownVersions": { "versionOffsets": [-1, 1, 2], "insertedZeroBytes": 53 }\n}\n')
json.loads(fixture.read_text())
print("installed")
