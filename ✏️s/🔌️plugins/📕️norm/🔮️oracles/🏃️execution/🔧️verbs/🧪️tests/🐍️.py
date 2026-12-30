"""🧪️ Verb laws: `declare_kinds` names a taxonomy row whose edit lacks a rule instead of crashing."""

import importlib.util
from pathlib import Path

import pytest

HERE = Path(__file__).resolve().parent.parent


def verbs():
    """🔧️ Import the document and verbs modules by path under the names the execution oracle registers."""
    import sys

    for alias, folder in (("semio_norm_vocabulary_document", "📄️document"), ("semio_norm_vocabulary_verbs", "🔧️verbs")):
        spec = importlib.util.spec_from_file_location(alias, HERE.parent / folder / "🐍️.py")
        module = importlib.util.module_from_spec(spec)
        sys.modules[alias] = module
        spec.loader.exec_module(module)
    return sys.modules["semio_norm_vocabulary_verbs"]


def test_row_edit_without_rule_is_named():
    module = verbs()
    row = {"artifact": "🏋️en1991", "kind": "insert-fatigue-model", "edits": [{"path": "fatigueModels", "item": "fatigue-model"}]}
    with pytest.raises(ValueError, match="insert-fatigue-model"):
        module.declare_kinds([row])


def test_valid_rows_are_declared():
    module = verbs()
    module.declare_kinds([
        {"artifact": "x", "kind": "change-a", "edits": [{"rule": "set-field", "path": "a[].b", "selectors": []}]},
        {"artifact": "x", "kind": "insert-a", "edits": [{"rule": "insert-item", "path": "a", "selectors": []}]},
        {"artifact": "x", "kind": "plain"},
    ])
    assert set(module.SETS) == {"change-a"} and set(module.DECLARED) == {"insert-a"}


def test_declared_optional_set_clear_and_inverse_keep_wire_payloads():
    module = verbs()
    selectors = [{"kind": "id", "key": "ventId"}]
    module.declare_kinds([
        {"artifact": "x", "kind": "change-vent-evidence", "edits": [{"rule": "set-field", "path": "ventSystems[].evidence", "selectors": selectors, "value": "newEvidence"}]},
        {"artifact": "x", "kind": "clear-vent-evidence", "edits": [{"rule": "set-field", "path": "ventSystems[].evidence", "selectors": selectors, "value": ""}]},
    ])
    kinds = ["change-vent-evidence", "clear-vent-evidence"]
    base = {"ventSystems": [{"id": "v", "evidence": None}]}
    change = {"ventId": "v", "newEvidence": {"hours": 720}}
    changed = module.apply_mutation(base, kinds[0], change)
    assert changed["ventSystems"][0]["evidence"] == {"hours": 720}
    assert module.inverse_mutation(kinds, base, kinds[0], change) == [(kinds[1], {"ventId": "v"})]
    clear = {"ventId": "v"}
    cleared = module.apply_mutation(changed, kinds[1], clear)
    assert cleared["ventSystems"][0].get("evidence") is None
    assert module.inverse_mutation(kinds, changed, kinds[1], clear) == [(kinds[0], change)]
    assert module.inverse_mutation(kinds, base, kinds[1], clear) == []


def test_multiple_explicit_fields_and_alternative_paths():
    module = verbs()
    selector = [{"kind": "id", "key": "id"}]
    module.declare_kinds([
        {"kind": "change-footing-interface", "edits": [
            {"rule": "set-field", "path": "footings[].baseInterfaceFrictionDeg", "selectors": selector, "value": "frictionDeg", "arguments": [{"argument": "reference", "kind": "sibling", "value": "baseInterfaceReference"}]},
            {"rule": "set-field", "path": "footings[].baseInterfaceReference", "selectors": selector, "value": "reference", "arguments": [{"argument": "frictionDeg", "kind": "sibling", "value": "baseInterfaceFrictionDeg"}]},
        ]},
        {"kind": "change-curve-points", "edits": [
            {"rule": "set-field", "path": "curves[].points", "selectors": selector, "value": "newPoints"},
            {"rule": "set-field", "path": "curves[].points[].y", "selectors": selector, "value": "newPoints"},
        ]},
    ])
    base = {"footings": [{"id": "f", "baseInterfaceFrictionDeg": 20, "baseInterfaceReference": "old"}], "curves": [{"id": "c", "points": [{"y": 1}]}]}
    payload = {"id": "f", "frictionDeg": 30, "reference": "new"}
    result = module.apply_mutation(base, "change-footing-interface", payload)
    assert result["footings"][0] == {"id": "f", "baseInterfaceFrictionDeg": 30, "baseInterfaceReference": "new"}
    assert module.inverse_mutation(["change-footing-interface"], base, "change-footing-interface", payload) == [("change-footing-interface", {"id": "f", "frictionDeg": 20, "reference": "old"})]
    assert module.apply_mutation(base, "change-curve-points", {"id": "c", "newPoints": [{"y": 2}]})["curves"][0]["points"] == [{"y": 2}]


def test_a_stated_zero_follows_its_entry_and_returns_with_it():
    module = verbs()
    module.declare_kinds([
        {"kind": "change-limit", "edits": [{"rule": "set-field", "path": "valves[].limit", "selectors": [{"kind": "id", "key": "id"}], "value": "newLimit"}]},
        {"kind": "change-stated-zero"},
        {"kind": "remove-stated-zero"},
    ])
    kinds = ["change-limit", *module.STATED_ZERO_KINDS]
    row = lambda name, reason: {"path": "valves[id=%s].limit" % name, "reason": reason}
    base = {"valves": [{"id": "a", "limit": 0}, {"id": "b", "limit": 0}], "statedZeros": [row("a", "sheet 1"), row("b", "sheet 2")]}
    for kind, arguments, left in [
        ("change-limit", {"id": "a", "newLimit": 0.3}, [row("b", "sheet 2")]),
        ("change-stated-zero", {"path": "valves[id=a].limit", "newReason": "sheet 9"}, [row("a", "sheet 9"), row("b", "sheet 2")]),
        ("remove-stated-zero", {"path": "valves[id=a].limit"}, [row("b", "sheet 2")]),
    ]:
        after = module.apply_mutation(base, kind, arguments)
        assert after["statedZeros"] == left
        for step in module.inverse_mutation(kinds, base, kind, arguments):
            after = module.apply_mutation(after, *step)
        assert after == base
    last = {**base, "statedZeros": [row("a", "sheet 1")]}
    assert "statedZeros" not in module.apply_mutation(last, "remove-stated-zero", {"path": "valves[id=a].limit"})
    with pytest.raises(module.Refused):
        module.apply_mutation(last, "remove-stated-zero", {"path": "valves[id=b].limit"})
