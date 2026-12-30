from pathlib import Path
import base64
import json

root = Path.cwd()
base = root / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🧪️tests/🧫️fixtures"
cases = json.loads((base / "🔣️.json").read_text())["cases"]
for case in cases:
    count = case["counters"]["sparsePoints"]
    if not case["commitReconstructionOps"]:
        assert case["qualityAppendOps"] == 0
        continue
    quality = {
        "count": count,
        "reprojectionErrorPx": base64.b64encode(bytes(count * 4)).decode(),
        "viewCount": base64.b64encode(bytes(count * 2)).decode(),
    }
    encoded = json.dumps(quality, separators=(",", ":")).encode()
    leaves = (len(encoded) + 4095) // 4096
    groups = (leaves + 15) // 16
    assert case["qualityAppendOps"] == groups, (case["document"], len(encoded), leaves, groups)
    print(case["document"], count, len(encoded), leaves, groups)
