import sys
sys.dont_write_bytecode = True
import importlib.util
import json
import math
from pathlib import Path

root = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests")
spec = importlib.util.spec_from_file_location("bcf_oracle", root / "💬️export-bim-1-bcf/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
case = root / "🧫️fixtures/🚪️bcf/🏢️frame"
model = json.loads((case / "model.json").read_text())
report, problems = oracle.report(case / "issues.bcf")
assert not problems, problems
assert set(report) == {row["title"] for row in model["issues"].values()}
for identity, issue in model["issues"].items():
    row = report[issue["title"]]
    for key in ("priority", "labels", "author", "assignee"):
        assert row[key] == issue[key], (identity, key, row[key], issue[key])
    assert row["status"] == {"InProgress": "In Progress"}.get(issue["status"], issue["status"])
    comments = sorted((c["author"], c["text"]) for c in model["issue_comments"].values() if c["issue"] == identity)
    assert sorted((c["author"], c["text"]) for c in row["comments"]) == comments
    assert len(row["selection"]) == len(issue["elements"])
    viewpoint = issue.get("viewpoint")
    assert (row["camera"] is None) == (viewpoint is None)
    if viewpoint:
        camera = viewpoint["camera"]
        azimuth, pitch, distance = camera["azimuth"], camera["pitch"], camera["distance"]
        look = [math.cos(pitch) * math.cos(azimuth), math.cos(pitch) * math.sin(azimuth), -math.sin(pitch)]
        up = [math.sin(pitch) * math.cos(azimuth), math.sin(pitch) * math.sin(azimuth), math.cos(pitch)]
        target = [camera["target"]["x"], camera["target"]["y"], camera["target_height"]]
        eye = [target[i] - distance * look[i] for i in range(3)]
        for name, expected in (("look", look), ("up", up), ("eye", eye)):
            assert all(abs(a - b) < 1e-8 for a, b in zip(row["camera"][name], expected)), (identity, name)
        for bound in ("min", "max"):
            assert row["section"][bound] == [viewpoint["section"][bound][axis] for axis in "xyz"]
        assert len(row["isolate"]) == len(viewpoint["isolate"])
print(f"BCF snapshot metadata, comments, camera and section agree for {len(report)} topics")
