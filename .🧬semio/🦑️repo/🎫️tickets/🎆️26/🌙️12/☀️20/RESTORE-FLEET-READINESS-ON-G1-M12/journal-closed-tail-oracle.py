from pathlib import Path
import json

ticket = Path(__file__).resolve().parent
cases = json.loads((ticket / "journal-closed-tail-cases.json").read_text())
published = b'{"published":true}\n'
states = {
    "exact": (published, True, True, True),
    "unclassified-tail": (published + b"unclassified child bytes\n", True, True, True),
    "short": (published[:-1], True, True, True),
    "invalid-boundary": (published[:-1] + b"x", True, True, True),
    "changed-head": (published, False, True, True),
    "foreign-origin": (published, True, False, True),
    "closed-lease": (published, True, True, False),
}
for case in cases:
    extent, same_head, origin, lease = states[case["condition"]]
    permit = lease and origin and same_head and len(extent) == len(published) and extent.endswith(b"\n")
    expected = case["result"] == "append"
    assert permit == expected, case
assert {case["condition"] for case in cases} == states.keys()
print(f"{len(cases)} independent closed extent decisions passed")
