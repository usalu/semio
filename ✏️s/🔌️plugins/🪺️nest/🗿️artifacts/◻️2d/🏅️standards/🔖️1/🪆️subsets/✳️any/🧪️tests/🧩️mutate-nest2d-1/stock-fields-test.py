#!/usr/bin/env python3
"""🧪️ Independent guarded stock-field and sparse-diff fixture checks."""

import copy
import importlib.util
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("stock_oracle", HERE / "🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
fixture = json.loads((HERE.parent / "🧫️fixtures/stock-field-concurrency.json").read_text())
base = json.loads((HERE.parent / "🧫️fixtures/🧬️mutations/🧨️delete-stock/🧨️removes-and-unplaces/📸️snapshot/⬅️before/🔣️.json").read_text())

def event(kind):
    return {"ChangeStock": {"id": fixture["stockId"], "edit": {"kind": kind, **fixture[kind]}}}

def applied(document, mutation):
    after, diff, outcome = oracle.apply(document, mutation)
    assert outcome["status"] == "applied", outcome
    return after, diff

cost, outline = event("cost"), event("outline")
a, _ = applied(base, cost)
a, _ = applied(a, outline)
b, _ = applied(base, outline)
b, _ = applied(b, cost)
assert a == b
assert applied(a, oracle.inverse(base, cost)[0])[0] == applied(base, outline)[0]
assert oracle.apply(a, cost)[2]["status"] == "rejected"
left, right = event("marginLeft"), event("marginRight")
a, diff = applied(base, left)
assert diff["stock"]["modified"][0]["patch"]["margin"] == {"left": 7.0, "right": None, "top": None, "bottom": None}
a, _ = applied(a, right)
b, _ = applied(base, right)
b, _ = applied(b, left)
assert a == b
assert applied(a, oracle.inverse(base, left)[0])[0] == applied(base, right)[0]
label = event("label")
a, _ = applied(base, label)
assert applied(a, oracle.inverse(base, label)[0])[0] == base
assert oracle.apply(base, {"ChangeStock": {"id": fixture["stockId"], "edit": {"kind": "quantity", "expected": 1, "replacement": 2}}})[2]["status"] == "rejected"
row = next(stock for stock in base["stock"] if stock["id"] == fixture["stockId"])
changes = {
    "label": (None, "piece"),
    "outline": (row["outline"], fixture["outline"]["replacement"]),
    "holes": (row["holes"], [row["zones"][0]["outline"]]),
    "zones": (row["zones"], []),
    "cost": (row["cost"], 3.0),
    "material": (None, "steel"),
    "thickness": (None, 2.0),
    "grainDegrees": (None, 90.0),
    "remnant": (row["remnant"], False),
    "marginLeft": (5.0, 6.0),
    "marginRight": (5.0, 6.0),
    "marginTop": (5.0, 6.0),
    "marginBottom": (5.0, 6.0),
}
for kind, (expected, replacement) in changes.items():
    operation = {"ChangeStock": {"id": row["id"], "edit": {"kind": kind, "expected": expected, "replacement": replacement}}}
    changed, _ = applied(base, operation)
    assert applied(changed, oracle.inverse(base, operation)[0])[0] == base, kind
    assert oracle.apply(changed, operation)[2]["status"] == "rejected", kind
negative = {"ChangeStock": {"id": row["id"], "edit": {"kind": "cost", "expected": row["cost"], "replacement": -1}}}
assert oracle.apply(base, negative)[2]["status"] == "rejected"
golden = HERE.parent / "🧫️fixtures/🧬️mutations/📐️change-stock/💰️changes-cost"
def read(name):
    return json.loads((golden / name / "🔣️.json").read_text())
golden_before = read("📸️snapshot/⬅️before")
golden_mutation = read("🦠️mutation")
golden_after, golden_diff, golden_outcome = oracle.apply(golden_before, golden_mutation)
assert golden_after == read("📸️snapshot/➡️after")
assert golden_diff == read("🔺️diff")
assert golden_outcome == read("🎯️outcome")
assert applied(golden_after, oracle.inverse(golden_before, golden_mutation)[0])[0] == golden_before
print("guarded stock field concurrency and golden checks passed")
