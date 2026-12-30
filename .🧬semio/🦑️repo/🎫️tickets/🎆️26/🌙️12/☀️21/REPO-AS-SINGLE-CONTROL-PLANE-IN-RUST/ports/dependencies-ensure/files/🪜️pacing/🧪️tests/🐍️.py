"""Independent oracle of ./🔣️.json: the same order and pacing from a separate implementation."""
import json, pathlib

cases = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text())
for row in cases["steps"]:
    selection = row["selection"]
    named = cases["declared"] if selection["kind"] == "all" else [selection["owner"]] if selection["kind"] == "scope" else selection["owners"]
    owners = sorted(set(named), key=lambda owner: (owner != ".", owner.encode()))
    expected = [None] if len(owners) <= 1 else [[owner] for owner in owners] + [None]
    assert expected == row["expected"], row["id"]
seen, after = [], None
for call in cases["pacing"]["calls"]:
    if after is None or call >= after:
        seen.append(call)
        after = call + cases["pacing"]["intervalMilliseconds"]
assert seen == cases["pacing"]["custodyAt"]
for row in cases["unasked"]:
    assert ("report" if row["published"] else "hold" if row["freeBytes"] < row["floorBytes"] else "run") == row["expected"], row["id"]


def later(error):
    if not isinstance(error, dict):
        return None
    if error.get("cause", {}).get("purpose") == "dependency-admission-refusal":
        return error["message"]
    return next((found for found in map(later, [error.get("cause"), *error.get("errors", [])]) if found), None)


for row in cases["later"]:
    assert later(row["error"]) == row["expected"], row["id"]
print("oracle agrees")
