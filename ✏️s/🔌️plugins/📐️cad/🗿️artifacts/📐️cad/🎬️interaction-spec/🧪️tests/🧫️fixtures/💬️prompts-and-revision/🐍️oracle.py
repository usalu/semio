"""💬️ Recomputes which prompts a state offers and what a drag does when a pointer event names an outdated preview.

python3 -I 🐍️oracle.py [--check]  check
python3 -I 🐍️oracle.py --write    regenerate the fixture
@see interaction-richness-contract.md
"""
import json
import pathlib
import sys

AT = {"kind": "const", "value": [0, 0, 0]}
UP = {"kind": "const", "value": [0, 0, 1]}


def field(name):
    return {"root": "context", "segments": [{"kind": "field", "name": name}]}


def read(name):
    return {"kind": "path", **field(name)}


def words(text):
    return {term: {"en": text, "de": text} for term in ("native", "reuse")}


def prompt(identity, when=None, values=None):
    item = {"kind": "label", "id": identity, "role": "prompt", "text": words(identity + (" {n}" if values else "")), "position": AT}
    if when:
        item["when"] = when
    if values:
        item["values"] = {"n": {"value": {"kind": "const", "value": 1}, "quantity": "count"}}
    return item


def mode_is(value):
    return {"name": value, "expr": {"kind": "binop", "operation": "==", "left": read("mode"), "right": {"kind": "const", "value": value}}}


ITEMS = [prompt("arc", "arc"), prompt("line", "line"), prompt("counted", "arc", True), prompt("any"), prompt("later")]
SPEC = {"guards": [mode_is("arc"), mode_is("line")], "machine": {"initial": "s", "states": [{"name": "s"}]}, "display": {"states": [{"state": "s", "items": ITEMS}]}}
MODES = {"arc": True, "line": False}


def prompts(name, context):
    holding = [item for item in ITEMS if "when" not in item or context.get("mode") == item["when"]]
    plain = [item["id"] for item in holding if "values" not in item]
    shown = [item["id"] for item in holding if "values" in item or item["id"] == plain[0]]
    return {"name": name, "kind": "prompts", "spec": SPEC, "context": context, "expect": {"shown": shown}}


def move(target=None, guard=None):
    height = {"kind": "call", "function": "dot", "args": [{"kind": "path", "root": "event", "segments": [{"kind": "field", "name": "point"}]}, UP]}
    return {"target": target, "effects": [{"mutation": "assign", "target": field("height"), "value": height}]} if target else {"effects": [{"mutation": "assign", "target": field("height"), "value": height}]}


DRAG = {"machine": {"initial": "base", "states": [
    {"name": "base", "on": [{"event": "pointer.down", "transitions": [{"target": "height"}]}]},
    {"name": "height", "pointerAxis": {"origin": AT, "direction": UP}, "on": [{"event": "pointer.move", "transitions": [move()]}, {"event": "pointer.down", "transitions": [move("done")]}]},
    {"name": "done", "final": True}]}}


def drag(name, steps):
    """A step is (event, point, seen): seen is the number of steps applied when the viewport computed its point, None names no revision."""
    state, height, states, out = "base", None, ["base"], []
    revision = {"base": 0, "height": 1, "done": 0}
    for event, point, seen in steps:
        current = seen is None or revision[states[seen]] == revision[state]
        if current:
            if state == "base" and event == "pointer.down":
                state = "height"
            elif state == "height" and point:
                height = point[2]
                state = "done" if event == "pointer.down" else state
        states.append(state)
        step = {"event": event, "point": point} if seen is None else {"event": event, "point": point, "seen": seen}
        out.append({**step, "expect": {"state": state, "height": height}})
    return {"name": name, "kind": "revision", "spec": DRAG, "steps": out}


def cases():
    return [
        prompts("the first holding prompt without values, and every holding prompt with values", {"mode": "arc"}),
        prompts("a later mode takes its own prompt", {"mode": "line"}),
        prompts("no guard holds: the last prompt without a guard", {"mode": "free"}),
        prompts("an unknown guard hides its prompt", {}),
        drag("click, fast move, late preview: the height never jumps", [("pointer.down", [2, 3, 0], 0), ("pointer.move", [7, 9, 0], 0), ("pointer.move", [2, 3, 1.5], 1), ("pointer.move", [8, 8, 0], 0), ("pointer.down", [2, 3, 2], 3)]),
        drag("a late click from the ground plane does not commit", [("pointer.down", [2, 3, 0], 0), ("pointer.down", [2, 3, 0], 0), ("pointer.down", [2, 3, 2.5], 2)]),
        drag("an event without a revision is not checked", [("pointer.down", [2, 3, 0], None), ("pointer.move", [2, 3, 1], None)]),
    ]


def rendered():
    dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(", ", ": "))
    head = {"schema": "cad.interaction-spec.prompts-and-revision", "note": "prompts: the label ids a state offers. revision: send with each pointer event the revision of the pointer-axis preview item (0 without one) as it was after `seen` steps; an outdated event is ignored entirely."}
    return "{\n" + "".join(f"  {dump(k)}: {dump(v)},\n" for k, v in head.items()) + '  "cases": [\n' + ",\n".join("    " + dump(case) for case in cases()) + "\n  ]\n}\n"


if __name__ == "__main__":
    fixture = pathlib.Path(__file__).with_name("🔣️.json")
    if sys.argv[1:] == ["--write"]:
        fixture.write_text(rendered(), encoding="utf8")
    elif fixture.read_text(encoding="utf8") != rendered():
        sys.exit("the cases differ from the recomputed ones; run with --write")
    print(f"{len(cases())} cases agree")
