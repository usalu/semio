"""📮️ Independent oracle of the ticket outbox cases: every expected request satisfies the coordinator's own request schema."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODULES = HERE.parents[2]
CASES = json.loads((HERE.parent / "🧫️fixtures" / "📮️ticket-outbox.json").read_text(encoding="utf-8"))
SCHEMA = json.loads((MODULES / "🖥️server/🎛️coordinator/🧬️schema/🔣️.json").read_text(encoding="utf-8"))["$defs"]
EXPORTS = {"/ticket/open": "TicketOpenRequest", "/ticket/close": "TicketCloseRequest", "/ticket/reopen": "TicketReopenRequest"}


def faults(body, export):
    shape = SCHEMA[export]
    yield from (f"lacks {name}" for name in shape["required"] if name not in body)
    yield from (f"declares no {name}" for name in body if name not in shape["properties"])
    for name, value in body.items():
        declared = shape["properties"].get(name, {})
        if "const" in declared and value != declared["const"]:
            yield f"{name} is not {declared['const']}"
        if len(value) < declared.get("minLength", 0):
            yield f"{name} is too short"


found = [f"{case['path']}: {fault}" for case in CASES["commands"] if case["path"] for fault in faults(case["body"], EXPORTS[case["path"]])]
found += [f"{answer['status']}: kept differs" for answer in CASES["answers"] if answer["kept"] != (answer["status"] >= 500 or answer["status"] in {401, 403, 408, 429})]
print("\n".join(found) or f"{len(CASES['commands'])} commands and {len(CASES['answers'])} answers agree")
sys.exit(1 if found else 0)
