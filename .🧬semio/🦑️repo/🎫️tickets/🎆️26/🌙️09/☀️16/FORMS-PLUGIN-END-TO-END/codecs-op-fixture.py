#!/usr/bin/env python3
"""Writes the neutral payloads of the shared Forms operation byte fixture; codecs-op-fixture.ts then fills in the bytes."""
import json, struct, sys

def tagged(value):
    if value is None: return {"kind": "null"}
    if isinstance(value, bool): return {"kind": "boolean", "value": value}
    if isinstance(value, int): return {"kind": "unsigned" if value >= 0 else "signed", "value": str(value)}
    if isinstance(value, float): return {"kind": "float", "bits": struct.pack(">d", value).hex()}
    if isinstance(value, str): return {"kind": "text", "value": value}
    if isinstance(value, bytes): return {"kind": "bytes", "octets": list(value)}
    if isinstance(value, list): return {"kind": "array", "items": [tagged(item) for item in value]}
    return {"kind": "object", "members": [{"name": name, "value": tagged(member)} for name, member in value.items()]}

var = lambda name: {"kind": "var", "name": name}
const = lambda value: {"kind": "const", "value": value}
condition = {"kind": "and", "items": [
    {"kind": "not", "expr": {"kind": "contains", "left": var("tags"), "right": const("世界 🧾️")}},
    {"kind": "greater", "left": var("age"), "right": const(18)},
    {"kind": "less", "left": const(-5), "right": const(2.5)},
    {"kind": "or", "items": [{"kind": "eq", "left": var("a"), "right": const(True)}, {"kind": "truthy", "expr": var("b")}]},
]}
block = {
    "id": "q1", "label": "Pick 世界", "kind": "matrix", "description": "", "required": True, "placeholder": "x" * 130,
    "default": {"z": 1, "a": bytes([0, 255]), "n": None}, "min": 0.0, "max": 10.0, "step": 0.5, "unit": "m", "text": "t",
    "options": [{"value": "a", "label": "A", "src": "a.png"}, {"value": "b", "label": "B"}], "fields": [{"key": "x", "label": "X", "value": -0.0}],
    "schema": "s", "src": "i.png", "accept": "image/*", "exampleId": "e", "params": {"depth": [1, -1, 1.5]}, "condition": condition,
    "rules": {"minLength": 0, "maxLength": 4294967295, "pattern": "[a-z]+", "minSelected": 1, "maxSelected": 2, "earliest": "2026-01-01", "latest": "2026-12-31", "message": "no"},
    "appearance": "images", "allowOther": True, "rows": [{"value": "r1", "label": "Row", "src": ""}], "alt": "alternative",
}
step = {"id": "s1", "title": "Step", "description": "d", "blocks": [block], "condition": condition}
response = {"id": "r1", "submittedAt": 9007199254740991, "definitionVersion": "1", "answers": [
    {"questionId": "file", "label": "File", "kind": "file", "value": {"name": "a.bin", "mediaType": "application/octet-stream", "size": 6, "content": bytes([0, 1, 10, 13, 128, 255])}},
    {"questionId": "q1", "label": "Pick", "kind": "matrix", "value": {"r2": "b", "r1": "a"}},
    {"questionId": "o", "label": "Other", "kind": "multi", "value": ["a", {"other": "something"}]},
    {"questionId": "n", "label": "Number", "kind": "number", "value": -9223372036854775808},
    {"questionId": "u", "label": "Unsigned", "kind": "number", "value": 18446744073709551615},
]}
change = lambda field, value: ("changeBlockField", {"blockId": "q1", "field": field, "value": value})
setting = lambda name, value: ("changeFormSetting", {"setting": name, "value": value})
cases = [
    ("createStep", {"step": step, "index": 0}), ("deleteStep", {"id": "s1"}), ("reorderStep", {"id": "s1", "beforeId": "s2"}), ("renameStep", {"id": "s1", "newTitle": "New"}),
    ("changeStepDescription", {"id": "s1", "newDescription": None}), ("createBlock", {"stepId": "s1", "block": block, "index": None}), ("deleteBlock", {"stepId": "s1", "id": "q1"}),
    ("moveBlockToStep", {"stepId": "s1", "blockId": "q1", "toStepId": "s2", "beforeId": None}), ("replaceBlock", {"stepId": "s1", "block": block}), ("changeFormTitle", {"newTitle": "Title"}),
    ("commitResponse", {"response": response, "index": None}), ("commitResponse", {"response": response, "index": 3, "restore": True}), ("discardResponse", {"id": "r1"}),
    change("rules", block["rules"]), change("appearance", "list"), change("allowOther", False), change("rows", block["rows"]), change("alt", None),
    change("options", block["options"]), change("condition", condition), change("default", bytes([7])),
    ("changeStepCondition", {"id": "s1", "newCondition": condition}), ("changeStepCondition", {"id": "s1", "newCondition": None}),
    setting("description", "Intro"), setting("welcome", {"title": "Welcome", "text": "", "button": "Start"}), setting("thanks", {"title": "Thanks"}), setting("submitLabel", "Senden"),
    setting("showProgress", True), setting("review", False), setting("closed", None), setting("responseLimit", 4294967295),
]
json.dump({"cases": [{"mutation": name, "payload": tagged(payload), "hex": ""} for name, payload in cases]}, open(sys.argv[1], "w"), ensure_ascii=False, indent=1)
