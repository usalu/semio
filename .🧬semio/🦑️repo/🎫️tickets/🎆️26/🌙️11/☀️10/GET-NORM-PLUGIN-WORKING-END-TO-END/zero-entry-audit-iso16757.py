"""🕳️ Runs the independent ISO 16757 outcome oracle over the shared table of forgotten entries and looks for a missing entry that passes a row. Usage: python <script>."""
import copy
import importlib.util
import json
from pathlib import Path
import sys

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "CLAUDE.md").exists())
subset = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
spec = importlib.util.spec_from_file_location("outcome", subset / "🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
table = subset / "🧪️tests/🧫️fixtures/🕳️forgotten-entries/🔣️.json"
cases = json.loads(table.read_text())
base = json.loads((table.parent / cases["document"]).read_text())

SETTLED = ("pass", "info")


def edited(edits):
    document = copy.deepcopy(base)
    for edit in edits:
        *parents, last = [int(part) if part.isdigit() else part for part in edit["at"].split("/")[1:]]
        owner = document
        for part in parents:
            owner = owner[part]
        owner[last]
        owner[last] = edit["value"]
    return document


rows = failed = 0
for case in cases["cases"]:
    got = {row["id"]: row for row in oracle.evaluate(edited(case["edits"]))["checks"]}
    for want in case["expect"]:
        rows += 1
        row = got.get(want["check"])
        holds = row is not None and row["status"] == want["status"] and (want["path"] is None or row["path"] == want["path"])
        failed += not holds
        if not holds:
            print("FAIL", case["id"], want, row)


def fields(node, at=""):
    """🍃️ Every number other than 0 and every text of a document, by JSON pointer."""
    if isinstance(node, dict):
        return [found for name, entry in node.items() for found in fields(entry, f"{at}/{name}")]
    if isinstance(node, list):
        return [found for index, entry in enumerate(node) for found in fields(entry, f"{at}/{index}")]
    return [(at, "" if isinstance(node, str) else 0)] if node and not isinstance(node, bool) else []


silent = []
for at, value in fields(base):
    try:
        rows_now = oracle.evaluate(edited([{"at": at, "value": value}]))["checks"]
    except KeyError:
        continue
    if all(row["status"] in SETTLED for row in rows_now):
        silent.append(at)
print("%d entries emptied one at a time, %d leave no row of the oracle open or failed:" % (len(fields(base)), len(silent)))
print("\n".join("  " + at for at in silent))
before = [row["id"] for row in oracle.evaluate(base)["checks"] if row["status"] not in SETTLED]
print("%d cases, %d of %d expected rows agree; open or failed rows of the reference document: %s" % (len(cases["cases"]), rows - failed, rows, before))
sys.exit(bool(failed or before))
