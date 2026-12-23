"""📥️ Independent model of the kept-document law: a whole-document load is one more step of a linear undo history.

A state is a document with its edits; a load remembers the state it replaced, an undo back at the load point restores it and
remembers the loaded state, a redo returns until a new edit is made. It generates the language-agnostic corpus `./🔣️.json`
that `./🦀️.rs` replays on real `.spr` histories.

Run `python3 "<this file>"` to verify the committed corpus (exit 1 on any difference); `SEMIO_FIXTURES_UPDATE=1` rewrites it.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import sys
from pathlib import Path

DOCUMENTS = {"plan": ["a1", "a2"], "import": ["b1"], "blank": [], "other": ["d1"]}

SCRIPTS = [
    ("load-undo-redo", "plan", ["load:import", "undo", "redo", "undo"]),
    ("edits-after-a-load-are-undone-first", "plan", ["load:import", "edit:c1", "undo", "undo"]),
    ("two-loads-need-two-undos", "plan", ["load:import", "load:other", "undo", "undo", "redo", "redo"]),
    ("a-new-edit-ends-the-redo-of-a-load", "plan", ["load:import", "undo", "edit:c1", "undo", "redo"]),
    ("an-edit-free-document-is-restored", "blank", ["load:import", "undo", "redo"]),
    ("loading-an-edit-free-document", "plan", ["load:blank", "undo", "redo"]),
    ("a-load-after-an-undone-load", "plan", ["load:import", "undo", "load:other", "undo", "redo"]),
    ("earlier-edits-are-reachable-after-the-undo", "plan", ["load:import", "undo", "undo", "redo", "redo"]),
]


def new_state(document: str) -> dict:
    """🌱️ A document as loaded: every edit applied, no kept state on either side."""
    return {"document": document, "edits": [[edit, True] for edit in DOCUMENTS[document]], "previous": None, "next": None}


def head(state: dict) -> str | None:
    """📍️ The last applied edit."""
    applied = [edit for edit, on in state["edits"] if on]
    return applied[-1] if applied else None


def step(state: dict, command: str) -> dict:
    """👣️ One command on the live state."""
    verb, _, argument = command.partition(":")
    if verb == "load":
        replaced = dict(copy.deepcopy(state), next=None)
        loaded = new_state(argument)
        loaded["previous"] = {"state": replaced, "head": head(loaded)}
        return loaded
    if verb == "edit":
        state["edits"].append([argument, True])
        return state
    slot = "previous" if verb == "undo" else "next"
    kept = state[slot]
    if kept and kept["head"] == head(state) and (verb == "undo" or kept["total"] == len(state["edits"])):
        leaving = dict(copy.deepcopy(state), **{slot: None})
        target = copy.deepcopy(kept["state"])
        target["next" if verb == "undo" else "previous"] = {"state": leaving, "head": head(target), "total": len(target["edits"])}
        return target
    order = reversed(state["edits"]) if verb == "undo" else iter(state["edits"])
    for edit in order:
        if edit[1] == (verb == "undo"):
            edit[1] = verb != "undo"
            break
    return state


def corpus() -> dict:
    """🧫️ Every script with the document and applied edits after each command."""
    scripts = []
    for identifier, opened, commands in SCRIPTS:
        state = new_state(opened)
        steps = []
        for command in commands:
            state = step(state, command)
            steps.append({"command": command, "document": state["document"], "applied": [edit for edit, on in state["edits"] if on]})
        scripts.append({"id": identifier, "open": opened, "steps": steps})
    return {"documents": DOCUMENTS, "scripts": scripts}


FIXTURE = Path(__file__).resolve().parent / "🔣️.json"
HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
SPEC = importlib.util.spec_from_file_location("fixture_update", HELPER)
fixture_update = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixture_update)


def main() -> int:
    """🚦️ Holds the committed corpus against this model."""
    fixture_update.expect_fixture(FIXTURE, json.dumps(corpus(), indent=2, ensure_ascii=False) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
