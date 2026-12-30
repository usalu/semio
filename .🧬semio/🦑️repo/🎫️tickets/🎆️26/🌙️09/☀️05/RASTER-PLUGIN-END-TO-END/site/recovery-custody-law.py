from pathlib import Path
import json

law = json.loads(Path(__file__).with_suffix(".json").read_text())
epoch = "e1"
held, groups, receipts, applied = {}, {}, {}, {}
for event in law["steps"]:
    kind = event["type"]
    if kind == "replace":
        epoch = event["epoch"]
        held, groups, receipts, applied = {}, {}, {}, {}
    elif event["epoch"] == epoch:
        if kind == "send":
            token = event["token"]
            assert token not in held
            held[token] = event["payload"]
            if "group" in event:
                groups.setdefault(event["group"], {"members": set(), "sealed": False})["members"].add(token)
        elif kind == "seal":
            groups[event["group"]]["sealed"] = True
        elif kind == "receipt":
            token_set = frozenset(event["covered"])
            if event["receipt"] in receipts:
                assert receipts[event["receipt"]] == token_set
            else:
                receipts[event["receipt"]] = token_set
                for token in token_set:
                    group = next((group for group in groups.values() if token in group["members"]), None)
                    if group is None or (group["sealed"] and group["members"] <= token_set):
                        held.pop(token, None)
        elif kind == "replay":
            key = event["token"]
            prior = applied.get(key)
            refused = prior is not None and prior != event["payload"]
            assert refused == event.get("refused", False)
            if not refused:
                applied[key] = event["payload"]
            assert len(applied) == event["applied"]
        else:
            raise AssertionError(kind)
    assert list(held) == event["expected"], event
print(f"{len(law['steps'])} abstract custody observations passed")
