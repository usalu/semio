"""📇️ Shared rows of the EN 1996 mutation `change-concentrated-action`: the taxonomy v2 row next to `change-concentrated-distance-a1` and the family count of the payload bindings. Prints the state; `--apply` writes. Exit 1 while a row is missing."""
import json, pathlib, sys

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
FIXTURES = ROOT / "✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures"
TAXONOMY = FIXTURES / "📇️mutation-leaf-taxonomy-v2/🔣️.json"
BINDINGS = FIXTURES / "🧭️payload-bindings/🧫️cases/🔣️.json"
NAMES = [("📏change-concentrated-distance-a1", "🏷️change-concentrated-action"), ("concentrated-distance-a1", "concentrated-action"), ("ConcentratedDistanceA1", "ConcentratedAction"), ("newDistanceA1M", "newAction"), ("distanceA1M", "action")]


def with_row(text):
    at = text.index('"kind": "change-concentrated-distance-a1"')
    start, end = text.rindex("\n    {\n", 0, at), text.index("\n    },", at) + len("\n    },")
    row = text[start:end]
    for old, new in NAMES:
        row = row.replace(old, new)
    return text[:end] + row + text[end:]


def main():
    taxonomy, bindings = TAXONOMY.read_text(encoding="utf-8"), BINDINGS.read_text(encoding="utf-8")
    missing = '"kind": "change-concentrated-action"' not in taxonomy
    if missing:
        taxonomy = with_row(taxonomy)
    count = sum(row["artifact"] == "🪨️en1996" for row in json.loads(taxonomy)["rows"])
    old = json.loads(bindings)["familyCounts"]["en1996"]
    print("taxonomy row missing" if missing else "taxonomy row present", "| en1996 kinds", count, "| familyCounts", old)
    if "--apply" in sys.argv:
        TAXONOMY.write_text(taxonomy, encoding="utf-8")
        BINDINGS.write_text(bindings.replace(f'"en1996": {old}', f'"en1996": {count}', 1), encoding="utf-8")
        return 0
    return 1 if missing or old != count else 0


if __name__ == "__main__":
    sys.exit(main())
