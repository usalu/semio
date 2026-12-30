import copy
import json
from pathlib import Path

fixture = json.loads((Path(__file__).parent / "🧫️table-causal-identity.json").read_text())

def check(state, draft):
    if state["owner"] != draft["owner"]:
        return "stale-owner"
    if state["table"] != draft["table"] or draft["row"] not in state["rows"] or draft["column"] not in state["columns"]:
        return "conflict"
    cell = next((c for c in state["cells"] if (c["row"], c["column"]) == (draft["row"], draft["column"])), None)
    return "accepted" if cell is not None and cell["stamp"] == draft["expectedStamp"] else "conflict"

def apply(state, event, seen_rows, seen_columns, seen_stamps):
    kind = event["type"]
    if kind == "write":
        assert event["stamp"] not in seen_stamps
        cell = next(c for c in state["cells"] if (c["row"], c["column"]) == (event["row"], event["column"]))
        cell.update(value=event["value"], stamp=event["stamp"])
        seen_stamps.add(event["stamp"])
    elif kind in ("replaceRow", "replaceColumn"):
        axis, key, seen = ("rows", "row", seen_rows) if kind == "replaceRow" else ("columns", "column", seen_columns)
        assert event["old"] in state[axis] and event["new"] not in seen
        targets = [c for c in state["cells"] if c[key] == event["old"]]
        assert len(targets) == len(event["stamps"]) and not (set(event["stamps"]) & seen_stamps)
        state[axis][state[axis].index(event["old"])] = event["new"]
        for cell, stamp in zip(targets, event["stamps"]):
            cell.update({key:event["new"], "stamp":stamp})
        seen.add(event["new"]); seen_stamps.update(event["stamps"])
    elif kind in ("moveRow", "moveColumn"):
        axis = "rows" if kind == "moveRow" else "columns"
        assert event["id"] in state[axis] and event["to"] < len(state[axis])
        state[axis].remove(event["id"]); state[axis].insert(event["to"], event["id"])
    elif kind == "owner": state["owner"] = {"document":event["document"], "incarnation":event["incarnation"]}
    elif kind == "table": state["table"] = {"id":event["id"], "incarnation":event["incarnation"]}
    else: assert kind == "geometry"

for row in fixture["cases"]:
    state, draft = copy.deepcopy(fixture["base"]), fixture["draft"]
    assert len({(c["row"],c["column"]) for c in state["cells"]}) == len(state["cells"])
    seen_rows, seen_columns = set(state["rows"]), set(state["columns"])
    seen_stamps = {c["stamp"] for c in state["cells"]}
    assert len(seen_stamps) == len(state["cells"])
    for event in row["events"]: apply(state,event,seen_rows,seen_columns,seen_stamps)
    if row.get("afterPrecheck"):
        assert check(state,draft) == "accepted", row["name"]
        for event in row["afterPrecheck"]: apply(state,event,seen_rows,seen_columns,seen_stamps)
    before = copy.deepcopy(state)
    result = check(state,draft)
    assert result == row["result"], (row["name"],result,row["result"])
    if result == "accepted":
        position = [state["rows"].index(draft["row"]),state["columns"].index(draft["column"])]
        assert position == row["position"], row["name"]
        apply(state,{"type":"write","row":draft["row"],"column":draft["column"],"value":draft["text"],"stamp":"v-commit"},seen_rows,seen_columns,seen_stamps)
        assert check(state,draft) == "conflict", row["name"]
    else:
        assert state == before, row["name"]
state=copy.deepcopy(fixture["base"])
seen_rows,seen_columns=set(state["rows"]),set(state["columns"])
seen_stamps={cell["stamp"] for cell in state["cells"]}
apply(state,{"type":"replaceRow","old":"r1","new":"r3","stamps":["v5","v6"]},seen_rows,seen_columns,seen_stamps)
assert next(cell for cell in state["cells"] if cell["row"]==state["rows"][0] and cell["column"]==state["columns"][0])["value"] == "A"
assert check(state,fixture["draft"]) == "conflict"
for invalid in ({"type":"replaceRow","old":"r3","new":"r1","stamps":["v7","v8"]},{"type":"write","row":"r3","column":"c1","value":"A","stamp":"v1"}):
    try: apply(state,invalid,seen_rows,seen_columns,seen_stamps)
    except AssertionError: pass
    else: raise AssertionError("reused identity or stamp accepted")
print("Independent causal oracle passed {} histories and rejected identity reuse".format(len(fixture["cases"])))
