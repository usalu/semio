from pathlib import Path
import json

fixture = json.loads(Path(__file__).with_name("handoff.cases.json").read_text())
seen = set()
for case in fixture["cases"]:
    assert case["id"] not in seen, case["id"]
    seen.add(case["id"])
    remote = "absent"
    grant = False
    peer = False
    owner = "none"
    output = "none"
    local = "absent"
    for number, step in enumerate(case["steps"], 1):
        event = step["event"]
        ok = False
        if event == "queue_remote" and remote == "absent":
            remote, ok = "queued", True
        elif event == "peer_waits" and not peer:
            peer, ok = True, True
        elif event == "peer_granted" and peer:
            peer, ok = False, True
        elif event == "grant_local" and not peer and not grant and owner == "none":
            grant, ok = True, True
        elif event in ("expire_local", "cancel_local") and grant and local != "running":
            grant, ok = False, True
        elif event == "withdraw" and remote == "queued" and grant and owner == "none":
            remote, owner, ok = "withdrawn", "local", True
        elif event == "remote_claim" and remote == "queued" and owner == "none":
            remote, owner, grant, ok = "claimed", "remote", False, True
        elif event == "ambiguous" and remote == "queued" and owner == "none":
            remote, owner, grant, ok = "unknown", "uncertain", False, True
        elif event == "remote_terminal" and remote == "claimed":
            remote, ok = "terminal", True
        elif event == "start_local" and owner == "local" and grant and local == "absent":
            local, ok = "running", True
        elif event == "local_terminal" and local == "running":
            local, grant, ok = "terminal", False, True
        elif event == "accept_remote" and remote == "terminal" and output == "none":
            output, ok = "remote", True
        elif event == "accept_local" and local == "terminal" and output == "none":
            output, ok = "local", True
        actual = {"ok": ok, "owner": owner, "output": output}
        assert actual == step["expect"], (case["id"], number, event, actual, step["expect"])
print(f"Independent reference passed: {len(seen)} lifecycle cases")
