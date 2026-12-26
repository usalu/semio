"""🔮️ The independent history model of the window-load law: it writes the cases and the values the steps must reach.
python3 oracle.py <out.json>"""
import json, sys


def adds(count):
    return [["add", 1 + index % 7] for index in range(count)]


RED_UNDONE = "a head with an undone or redoable edit is not windowed yet: the whole log is loaded"
RED_ORDER = "a head with a reordered edit is not windowed yet: the whole log is loaded"
RED_DAMAGE = "a damaged record fails the whole-log decode: opening by head does not succeed yet"
CASES = [
    {"name": "empty", "steps": [], "whole": "nothing to leave out"},
    {"name": "one", "steps": adds(1)},
    {"name": "seven", "steps": adds(7)},
    {"name": "thirty-two", "steps": adds(32)},
    {"name": "three-hundred", "steps": adds(300)},
    {"name": "head-horizon", "steps": adds(16)},
    {"name": "head-horizon-and-one", "steps": adds(17)},
    {"name": "set-then-add", "steps": [["set", 40], ["add", 2], ["set", 5], ["add", 3]]},
    {"name": "edits-inside-the-window", "steps": adds(7) + [["save"], ["add", 2], ["add", 3]]},
    {"name": "checkpoint", "steps": adds(3) + [["checkpoint"], ["add", 4]]},
    {"name": "alternative", "steps": adds(2) + [["checkpoint"], ["alternative"], ["add", 5]]},
    {"name": "undo-and-redo", "steps": adds(3) + [["undo"], ["redo"]]},
    {"name": "undone-edit-before-the-window", "steps": adds(3) + [["undo"]], "knownRed": RED_UNDONE},
    {"name": "undone-edit-inside-the-window", "steps": adds(7) + [["save"], ["add", 2], ["undo"]], "knownRed": RED_UNDONE},
    {"name": "undo-then-a-new-edit", "steps": adds(3) + [["undo"], ["add", 9]], "knownRed": RED_UNDONE},
    {"name": "reordered-edit", "steps": [["laneAdd", "Document", 1], ["laneAdd", "Interaction", 2], ["laneAdd", "Document", 3], ["laneAdd", "Interaction", 4], ["laneUndo", "Document"], ["laneRedo", "Document"]], "knownRed": RED_ORDER},
    {"name": "damaged-head", "steps": adds(7), "damage": "head", "whole": "a damaged head falls back to the whole log"},
    {"name": "damaged-old-record", "steps": adds(40), "damage": "record", "knownRed": RED_DAMAGE},
]


def model(steps):
    applied, redo = [], []
    for step in steps:
        kind = step[0]
        if kind in ("add", "set"):
            applied.append(("Document", kind, step[1]))
            redo = []
        elif kind == "laneAdd":
            applied.append((step[1], "add", step[2]))
            redo = [edit for edit in redo if edit[0] != step[1]]
        elif kind in ("undo", "laneUndo"):
            lane = step[1] if len(step) > 1 else "Document"
            at = max(index for index, edit in enumerate(applied) if edit[0] == lane)
            redo.append(applied.pop(at))
        elif kind in ("redo", "laneRedo"):
            lane = step[1] if len(step) > 1 else "Document"
            at = max(index for index, edit in enumerate(redo) if edit[0] == lane)
            applied.append(redo.pop(at))
    value = 0
    for _, kind, operand in applied:
        value = operand if kind == "set" else value + operand
    return value, len(applied)


for case in CASES:
    case["value"], case["edits"] = model(case["steps"])
    steps = case["steps"]
    saved = next((index for index, step in enumerate(steps) if step == ["save"]), None)
    case["rows"] = 0 if saved is None else sum(step[0] in ("add", "set") for step in steps[saved + 1:])
with open(sys.argv[1], "w", encoding="utf-8") as out:
    json.dump({"next": 100, "cases": CASES, "units": [1, 7, 32, 300]}, out, ensure_ascii=False, indent=1)
    out.write("\n")
