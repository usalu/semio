"""🧪 Check the independent custody state machine against the neutral cases."""
import json
from pathlib import Path

ticket = Path(__file__).parent
cases = json.loads((ticket / "typed-download-custody-dec13.json").read_text())

def retire(owner, token, funded, destination_available):
    if owner["kind"] != "typed" or owner["token"] != token:
        return "unknown"
    if not funded or not destination_available:
        return "pending"
    owner["kind"] = "retired"
    return "accepted"

for case in cases:
    owner = dict(case["owner"])
    if case["action"] == "read":
        result = "unknown" if owner["kind"] != "typed" or owner["token"] != case["request"] else "readable"
    else:
        result = retire(owner, case["request"], case["funded"], case["destination_available"])
    assert result == case["expected"], case["name"]
    assert owner["kind"] == ("retired" if result == "accepted" else case["owner"]["kind"]), case["name"]
    if result == "accepted":
        assert retire(owner, case["request"], True, True) == "unknown"
print(f"{len(cases)} custody scenarios passed; model only")
