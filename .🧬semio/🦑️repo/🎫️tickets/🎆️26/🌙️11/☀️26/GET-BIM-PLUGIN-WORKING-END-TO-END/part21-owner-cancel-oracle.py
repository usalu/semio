from pathlib import Path
import json
v=json.loads(Path(__file__).with_name("part21-owner-cancel.json").read_text())
for phase in ("preflight","output"):
    owner={"row_id":v["row_id"]};pending=False;prepared=committed=0
    for action in v[phase]:
        if action=="prepare":
            if not pending: pending=True;prepared+=1
        elif action=="commit":
            assert pending;pending=False;committed+=1
        elif action=="cancel":
            recovered=owner;owner=None
            assert recovered["row_id"]==v["row_id"]
    assert prepared==v["expected_prepared"] and committed==v["expected_committed"]
print("pending candidate cancellation preserves source identity in both phase vectors")
