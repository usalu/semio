#!/usr/bin/env python3
"""🧪️ Reject stale staged linear publications and quantity/placement edits."""

import copy
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("nest_oracle", here / "🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
root = here.parent / "🧫️fixtures/🧬️mutations"

for pattern in ("*begin-linear-result*", "*append-linear-result*", "*seal-linear-result*", "*clear-linear-stage*", "*truncate-linear-stage*", "*unseal-linear-result*"):
    case = next(root.glob(pattern + "/*"))
    def read(name): return json.loads((case / name / "🔣️.json").read_text())
    before, mutation = read("📸️snapshot/⬅️before"), read("🦠️mutation")
    kind = next(iter(mutation))
    assert oracle.linear_source(before["rules"]["linear"]) == mutation[kind]["source"]
    tampered = copy.deepcopy(mutation)
    tampered[kind]["source"] += "-stale"
    after, _, outcome = oracle.apply(before, tampered)
    assert after == before and outcome["status"] == "rejected", kind
    if kind in ("TruncateLinearStage", "UnsealLinearResult"):
        tampered = copy.deepcopy(mutation)
        field = "expectedTail" if kind == "TruncateLinearStage" else "expectedResult"
        tampered[kind][field] += "-stale"
        after, _, outcome = oracle.apply(before, tampered)
        assert after == before and outcome["status"] == "rejected", kind

for pattern in ("*set-part-quantity*", "*set-stock-quantity*", "*resize-stock*", "*change-placement*"):
    case = next(root.glob(pattern + "/*"))
    def read(name): return json.loads((case / name / "🔣️.json").read_text())
    before, mutation = read("📸️snapshot/⬅️before"), read("🦠️mutation")
    kind = next(iter(mutation)); tampered = copy.deepcopy(mutation)
    if kind == "ChangePlacement": tampered[kind]["expected"]["pose"]["x"] += 1
    elif kind == "ResizeStock": tampered[kind]["expected"]["width"] += 1
    else: tampered[kind]["expected"] += 1
    after, _, outcome = oracle.apply(before, tampered)
    assert after == before and outcome["status"] == "rejected", kind

print("stale publication and inventory guards passed")
