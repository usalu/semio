#!/usr/bin/env python3
"""🧪️ Independent guarded rule-field concurrency checks."""

import copy
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("nest3d_oracle", here / "🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
fixtures = here.parent / "🧪️tests/🧫️fixtures"
cases = json.loads((fixtures / "rule-field-concurrency.json").read_text())
base = json.loads((fixtures / "🔣️.json").read_text())["base"]

def event(kind):
    return {"mutation": "changeRules", "edit": {"kind": kind, **cases[kind]}}

def apply(before, mutation):
    after = oracle.apply(before, mutation)
    assert oracle.outcome(before, mutation, after)["status"] == "applied"
    return after

for first, second in (("seed", "objective"), ("balanceX", "balanceY")):
    a, b = event(first), event(second)
    left = apply(apply(base, a), b)
    right = apply(apply(base, b), a)
    assert left == right
    undo = oracle.inverse(base, a)
    assert len(undo) == 1 and apply(left, undo[0]) == apply(base, b)
    stale = oracle.apply(left, a)
    assert stale == left and oracle.outcome(left, a, stale)["status"] == "rejected"
    delta = oracle.delta(base, apply(base, a), a)
    assert delta["rules"] == {"edits": [a["edit"]]}

for field in ("balance", "workLimit"):
    edit = event(field)
    changed = apply(base, edit)
    assert field not in changed["rules"]
    assert apply(changed, oracle.inverse(base, edit)[0]) == base

edited = apply(base, event("balanceX"))
disabled = oracle.apply(edited, event("balance"))
assert disabled == edited and oracle.outcome(edited, event("balance"), disabled)["status"] == "rejected"
without = apply(base, event("balance"))
invalid = oracle.apply(without, event("balanceX"))
assert invalid == without and oracle.outcome(without, event("balanceX"), invalid)["status"] == "rejected"
print("guarded 3D rule concurrency checks passed")
