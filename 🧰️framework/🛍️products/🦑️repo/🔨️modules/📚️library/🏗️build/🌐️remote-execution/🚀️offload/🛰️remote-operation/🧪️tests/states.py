"""Independent oracle of the state tracker: replays every scenario of states.json with its own small state machine (a table for the phases, the regular expressions of the schema for the worker lines) and prints, per scenario, the states it tells, the output it shows, the heartbeats and the abort count."""
import json, re, sys

SCHEMA = json.load(open(sys.argv[2], encoding="utf8"))
RULES = SCHEMA["policy"]["states"]
PHASES = RULES["phaseStates"]
PREFIX = RULES["notePrefix"]
BEAT = RULES["heartbeatSeconds"] * 1000

def replay(scenario):
    told, shown, beats, aborts = [], {}, [], 0
    cur = {"state": "preparing-here", "step": None, "fields": {"phase": "start"}, "worker": None, "ended": False, "told": 0, "buffer": "", "seen": False}
    told.append(("preparing-here", None, False))
    def tell(heartbeat, at):
        told.append((cur["state"], cur["step"], heartbeat))
        cur["told"] = at
    def go(state, step, fields, at):
        if cur["ended"]:
            return
        if (state, step, fields) == (cur["state"], cur["step"], cur["fields"]):
            return
        cur.update(state=state, step=step, fields=fields)
        tell(False, at)
    for index, event in enumerate(scenario["events"]):
        at, what = event["at"], event["do"]
        if what == "phase":
            nxt = PHASES.get(event["name"])
            if nxt and not cur["ended"]:
                go(nxt, None, {"phase": event["name"], **({"reasons": ""} if nxt == "waiting-for-worker" else {})}, at)
        elif what == "waiting" and not cur["ended"]:
            cur["worker"] = None
            go("waiting-for-worker", None, {"phase": "execution", "reasons": "; ".join(event["reasons"]), "seconds": event["seconds"]}, at)
        elif what == "accepted" and not cur["ended"]:
            cur["worker"], cur["seen"] = event["worker"], False
            go("accepted", None, {}, at)
        elif what == "output":
            cur["buffer"] += event["text"]
            *rows, cur["buffer"] = cur["buffer"].split("\n")
            out = []
            for row in rows:
                if row.startswith(PREFIX):
                    cur["seen"] = True
                    try:
                        note = json.loads(row[len(PREFIX):])
                        if cur["worker"] is not None or note["state"] == "running":
                            go(note["state"], note["step"], note.get("fields", {}), at)
                    except ValueError:
                        pass
                    continue
                matched = False
                for rule in RULES["rules"]:
                    m = re.search(rule["pattern"], row)
                    if m:
                        values = {name: int(m.group(i + 1)) for i, name in enumerate(rule["groups"])}
                        if cur["worker"] is not None or rule["state"] == "running":
                            go(rule["state"], rule["step"], values, at)
                        matched = True
                        break
                if not matched and cur["state"] == "accepted" and not cur["seen"] and row.strip():
                    go("running", None, {}, at)
                out.append(row)
            shown[str(index)] = "".join(r + "\n" for r in out)
        elif what == "progress" and cur["worker"] is not None and not cur["ended"]:
            go("running", None, {"done": event["done"], "total": event["total"]}, at)
        elif what == "finish" and not cur["ended"]:
            cur.update(state=event["outcome"], step=None, ended=True)
            tell(False, at)
        elif what == "cancel" and not cur["ended"]:
            cur.update(state="cancelled", step=None, ended=True)
            tell(False, at)
            aborts += 1
        elif what == "tick" and not cur["ended"] and at - cur["told"] >= BEAT:
            tell(True, at)
            beats.append(at)
    return {"emitted": [{"state": s, "step": st, "heartbeat": h} for s, st, h in told], "shown": shown, "heartbeats": beats, "aborts": aborts, "final": cur["state"]}

rows = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps([replay(row) for row in rows]))
