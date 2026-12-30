"""🪟️ Verify the committed compound quintets against the independent Python implementation."""

import importlib.util
import json
from pathlib import Path

root = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
owner = root / "🧪️tests/🏛️mutate-energy-model-1/🪟️compound/🐍️.py"
spec = importlib.util.spec_from_file_location("compound_oracle", owner)
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
cases = root / "🧪️tests/🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices"

for name in ("✅️moves", "⛔️missing"):
    folder = cases / name
    read = lambda suffix: json.loads((folder / suffix / "🔣️.json").read_text())
    before = read("📸️snapshot/⬅️before")
    payload = read("🦠️mutation")
    expected = read("📸️snapshot/➡️after")
    outcome = read("🎯️outcome")
    expected_diff = read("🔺️diff")
    args = {key: value for key, value in payload.items() if key != "mutation"}
    actual, actual_outcome = oracle.forward(before, args)
    assert actual == expected, name
    assert actual_outcome == outcome, name
    restored = actual
    for kind, inverse in oracle.inverse(before, args):
        assert kind == oracle.KIND
        restored, inverse_outcome = oracle.forward(restored, inverse)
        assert inverse_outcome["status"] == "applied", name
    assert restored == before, name
    if outcome["status"] == "applied":
        host = next(row for row in before["model"]["surfaces"] if row["id"] == args["id"])
        changed = sorted(({"id": row["id"], "vertices_m": row["newVerticesM"]} for row in args["apertures"] if next(old for old in before["model"]["fenestrations"] if old["id"] == row["id"])["vertices_m"] != row["newVerticesM"]), key=lambda row: row["id"])
        expected_parts = {}
        if host["vertices_m"] != args["newVerticesM"]:
            expected_parts["surfaces"] = {"modified": [{"id": args["id"], "vertices_m": args["newVerticesM"]}]}
        if changed:
            expected_parts["fenestrations"] = {"modified": changed}
        assert expected_diff == {"model": expected_parts}, name
    else:
        assert expected_diff == {}, name
    print(name, "passed")
