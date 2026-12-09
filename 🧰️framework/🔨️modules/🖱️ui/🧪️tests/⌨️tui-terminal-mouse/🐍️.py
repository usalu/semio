"""🖱️ Oracle of the terminal pointer reports: prompt_toolkit's own decode tables turn the report bytes a child reads back into button, event type, modifiers and cell.

`xterm_sgr_mouse_events`, `typical_mouse_events` and `urxvt_mouse_events` are the tables its mouse key binding looks a report up in; the coordinate arithmetic below is the binding's own. A report outside a table, or one whose table row names an unknown button or modifier, is not decoded by prompt_toolkit and carries `decodes: false` in the shared cases; the oracle checks that claim against the tables before it answers.

@see https://github.com/prompt-toolkit/python-prompt-toolkit/blob/3.0.48/src/prompt_toolkit/key_binding/bindings/mouse.py
@see ./🥒️.feature
@see ../🧫️fixtures/⌨️tui-terminal-mouse/🔣️.json
"""

# region 🔖️Imports
import json

from prompt_toolkit.key_binding.bindings import mouse
from prompt_toolkit.mouse_events import MouseButton, MouseEventType, MouseModifier

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
CASES = "shared://⌨️tui-terminal-mouse/🔣️.json"
BUTTONS = {MouseButton.LEFT: "left", MouseButton.MIDDLE: "middle", MouseButton.RIGHT: "right", MouseButton.NONE: None}
MODIFIERS = [(MouseModifier.SHIFT, "shift"), (MouseModifier.ALT, "alt"), (MouseModifier.CONTROL, "ctrl")]


def row(report):
    """📖️ The table row and the 1-based cell a report decodes to, or ``None`` when no table of prompt_toolkit names the report."""
    if report[2] == "M":
        code, x, y = map(ord, report[3:])
        return mouse.typical_mouse_events.get(code), x - 32, y - 32
    data = report[2:]
    sgr = data[:1] == "<"
    code, x, y = map(int, data[1:-1].split(";") if sgr else data[:-1].split(";"))
    if sgr:
        return mouse.xterm_sgr_mouse_events.get((code, data[-1])), x, y
    return mouse.urxvt_mouse_events.get(code), x, y


def event(report):
    """🔎️ The event a report decodes to in the vocabulary of the shared cases, or ``None`` when prompt_toolkit does not decode it."""
    found, x, y = row(report)
    if found is None:
        return None
    button, kind, modifiers = found
    if button == MouseButton.UNKNOWN:
        return None
    named = {MouseEventType.MOUSE_DOWN: "down", MouseEventType.MOUSE_UP: "up", MouseEventType.SCROLL_UP: "wheel_up", MouseEventType.SCROLL_DOWN: "wheel_down"}.get(kind)
    if kind == MouseEventType.MOUSE_MOVE:
        named = "move" if button == MouseButton.NONE else "drag"
    return {"kind": named, "button": BUTTONS[button], "mods": [name for flag, name in MODIFIERS if flag in modifiers], "x": x - 1, "y": y - 1}


def reports(ctx):
    """🖱️ What prompt_toolkit decodes every report of the shared cases to; the report is the fixture's own bytes."""
    produced = {}
    for index, case in enumerate(json.loads(ctx.input_bytes(CASES))["cases"]):
        report = case["bytes"]
        decoded = event(report) if report else None
        if (decoded is not None) != case["decodes"]:
            raise AssertionError("case %d: the shared cases say decodes=%r, prompt_toolkit says %r" % (index, case["decodes"], decoded))
        produced["%03d" % index] = {"bytes": list(report.encode("utf-8")), "event": decoded}
    return Outcome(produced)


# endregion 🔖️Reference


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: prompt_toolkit's decode tables are the reference, the Rust encoder is judged against them."""
    return Adapter("python").oracle("pointer-reports-round-trip", reports)


# endregion 🔖️Registration
