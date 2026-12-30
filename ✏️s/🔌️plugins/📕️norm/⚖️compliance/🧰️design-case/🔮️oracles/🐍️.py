#!/usr/bin/env python3
"""🗂️ Independent oracle of the design-case bridge: re-derives catalogue search and the first-order sizing remedy from the committed fixture, and checks an artifact input vocabulary (unique rows, bilingual labels, derivable unit symbols, valid choices and bounds).
Usage: python3 -I 🐍️.py [vocabulary.json ...]  (fixture: ../🧪️tests/🧫️fixtures/🔣️.json). Prints one JSON line. No third-party package covers catalogue search; the formulation is independent of the Rust code on purpose.
"""
import importlib.util
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
FIXTURE = HERE.parent / "🧪️tests" / "🧫️fixtures" / "🔣️.json"
UNITS = HERE.parent.parent / "📐️quantities-clauses-and-text" / "🔢️units" / "🔮️oracles" / "🐍️.py"


def fold(text):
    return "".join(ch for ch in text.lower() if ch not in " -_.§")


def search(entries, query):
    tokens = [t for t in (fold(w) for w in query.split()) if t]
    hits = []
    for index, entry in enumerate(entries):
        fields = [fold(entry[k]) for k in ("id", "part", "clause", "en", "de")]
        if all(any(t in f for f in fields) for t in tokens):
            ident, clause = fold(entry["id"]), fold(entry["clause"])
            rank = 0 if any(t == ident for t in tokens) else 1 if any(clause.startswith(t) for t in tokens) else 2
            hits.append((rank, index, entry["id"]))
    return [h[2] for h in sorted(hits)]


def issue(rule, value):
    """🕳️ Outside its bounds a value is wrong; a 0 inside them is open only where the input is marked as needed."""
    if min(max(value, rule["min"]), rule["max"]) != value:
        return "outOfRange"
    if rule.get("yesNo") and value not in (0, 1):
        return "notYesNo"
    if rule.get("whole") and value != int(value):
        return "fraction"
    return "zero" if rule["needed"] and not value else "none"


def check_fixture():
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    for case in fixture["searches"]:
        got = search(fixture["entries"], case["query"])
        assert got == case["ids"], (case["query"], got, case["ids"])
    for lever in fixture["levers"]:
        assert abs(lever["current"] * lever["utilization"] - lever["required"]) < 1e-9, lever
    for row in fixture["values"]:
        found = issue(fixture["inputs"][row["key"]], row["value"])
        assert (found, found not in ("outOfRange", "fraction", "notYesNo")) == (row["issue"], row["calculates"]), row
    return len(fixture["searches"]), len(fixture["levers"])


def check_marks(path, rows):
    """🔢️ A count, class or yes or no row has no unit, is scoped where its key also names another quantity, and holds for the demo values."""
    numbers = [row for row in rows if row["kind"] in ("number", "vector", "series")]
    for row in numbers:
        if row.get("whole") or row.get("yesNo"):
            assert row["unit"] == "1", ("a count or an answer has no unit", row["key"])
            assert row["scope"] or sum(other["key"] == row["key"] for other in numbers) == 1, ("the mark needs a scope", row["key"])
    demo = pathlib.Path(path).resolve().parent.parent / "🗂️cases" / "🌱️demo" / "🔣️.json"
    for entry, data in json.loads(demo.read_text(encoding="utf-8"))["entries"].items() if demo.exists() else ():
        for key, value in [*data.get("numbers", {}).items(), *data.get("vectors", {}).items()]:
            found = [row for row in numbers if row["key"] == key and (not row["scope"] or entry in row["scope"].split(","))]
            rule = next((row for row in found if row["scope"]), found[0] if found else {})
            for item in value if isinstance(value, list) else [value]:
                assert not rule.get("whole") or item == int(item), (entry, key, item)
                assert not rule.get("yesNo") or item in (0, 1), (entry, key, item)


def check_vocabulary(path):
    spec = importlib.util.spec_from_file_location("unit_oracle", UNITS)
    units = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(units)
    doc = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    check_marks(path, doc["inputs"])
    seen = set()
    for row in doc["inputs"]:
        ident = (row["key"], row["scope"])
        assert ident not in seen, ("duplicate row", ident)
        seen.add(ident)
        assert row["en"].strip() and row["de"].strip(), ("unlabelled", ident)
        if row.get("yesNo"):
            assert row["kind"] in ("number", "vector", "series") and row.get("min", 0) == 0 and row.get("max", 1) == 1 and row.get("example", 0) in (0, 1), ident
        if row.get("whole"):
            assert row["kind"] in ("number", "vector", "series") and all(float(row[k]).is_integer() for k in ("min", "max", "example") if k in row), ident
        if row["kind"] in ("number", "vector", "series"):
            units.unit(row["unit"])
            assert "choices" not in row
            if "min" in row or "max" in row:
                assert row["min"] <= row["max"], ident
        elif row["kind"] == "choice":
            values = [c["value"] for c in row["choices"]]
            assert values and len(values) == len(set(values)), ident
            assert row.get("example", values[0]) in values, ident
        else:
            assert "choices" not in row and "unit" not in row, ident
    return len(doc["inputs"])


if __name__ == "__main__":
    searches, levers = check_fixture()
    print(json.dumps({"searches": searches, "levers": levers, "vocabularies": [check_vocabulary(p) for p in sys.argv[1:]]}))
