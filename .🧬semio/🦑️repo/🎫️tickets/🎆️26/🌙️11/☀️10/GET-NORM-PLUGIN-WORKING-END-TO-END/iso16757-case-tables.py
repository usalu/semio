"""🧪️ Runs the Python oracle of the ISO 16757 check outcome on the committed case tables and compares status and path with the expected ones. Usage: python <script>."""
import copy
import importlib.util
import json
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "CLAUDE.md").exists())
subset = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
spec = importlib.util.spec_from_file_location("oracle", subset / "🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
wrong = count = 0
for name in ("🕳️forgotten-entries", "🛡️unsafe-side"):
    folder = subset / "🧪️tests/🧫️fixtures" / name
    table = json.loads((folder / "🔣️.json").read_text(encoding="utf8"))
    reference = json.loads((folder / table["document"]).read_text(encoding="utf8"))
    for case in table["cases"]:
        tree = copy.deepcopy(reference)
        for edit in case["edits"]:
            *parents, last = edit["at"].strip("/").split("/")
            node = tree
            for key in parents:
                node = node[int(key) if isinstance(node, list) else key]
            node[int(last) if isinstance(node, list) else last] = edit["value"]
        rows = {row["id"]: row for row in oracle.evaluate(tree)["checks"]}
        for expected in case["expect"]:
            count += 1
            row = rows.get(expected["check"])
            if row is None or row["status"] != expected["status"] or expected.get("path") not in (None, row["path"]) and row["path"] is not None:
                wrong += 1
                print(name, case["id"], expected, row and (row["status"], row["path"]))
print(f"{count} expectations, {wrong} differ")
