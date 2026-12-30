"""🔮️ Independent oracle of the coordinator's shared cases, in Python's standard library. `--write` records the expected answers, otherwise they are checked."""
import hashlib
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURES = HERE.parent / "🧫️fixtures"
SCHEMA = HERE.parents[1] / "🧬️schema" / "🔣️.json"
EXPECTED = FIXTURES / "🔮️expected.json"


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def go_json(value):
    text = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    for plain, escaped in (("<", "\\u003c"), (">", "\\u003e"), ("&", "\\u0026"), ("\u2028", "\\u2028"), ("\u2029", "\\u2029")):
        text = text.replace(plain, escaped)
    return text


def record(entry, sequence):
    head = [entry["stream"], str(sequence), entry["id"], str(entry["generation"]), entry["type"]]
    checksum = hashlib.sha256(("\0".join(head) + "\0" + go_json(entry["payload"])).encode()).hexdigest()
    members = [("stream", go_json(entry["stream"])), ("sequence", str(sequence)), ("id", go_json(entry["id"])), ("generation", str(entry["generation"])), ("type", go_json(entry["type"])), ("payload", go_json(entry["payload"])), ("checksum", go_json(checksum))]
    return checksum, "{" + ",".join(f'"{name}":{value}' for name, value in members) + "}\n"


def appended():
    records = [record(entry, index + 1) for index, entry in enumerate(load(FIXTURES / "📜️append-vectors.json")["inputs"])]
    return {"checksums": [checksum for checksum, _ in records], "log": "".join(line for _, line in records)}


def measured(log):
    rows = [(int(a), b, c == "true", int(d)) for a, b, c, d in re.findall(r"^FAULT failAt=(\d+) outcome=(\w+) unchanged=(true|false) replay=(\d+)$", log, re.M)]
    planned = load(FIXTURES / "💥️filesystem-fault-recovery" / "💥️fault-plan.json")["failAt"]
    faults = [f"index {index}: not measured" for index in planned if index not in {row[0] for row in rows}]
    faults += [f"index {index}: {outcome} with {'the same' if unchanged else 'changed'} bytes replays {replay}" for index, outcome, unchanged, replay in rows if (outcome == "refused") != unchanged or replay != (1 if unchanged else 2)]
    return faults


def answers():
    requests = load(FIXTURES / "🌐️http-route-contract" / "🌐️requests.json")["requests"]
    shapes = load(SCHEMA)["$defs"]
    bodies = {"/ticket/open": "TicketOpenRequest", "/ticket/close": "TicketCloseRequest", "/ticket/reopen": "TicketReopenRequest"}
    reads = {"/healthz", "/tickets", "/warnings", "/breachs"}
    opened, found = set(), []
    for request in requests:
        path, _, query = request["path"].partition("?")
        body = request.get("body", {})
        get = path in reads or (path.startswith("/ticket/") and path not in bodies)
        required = [name for name in shapes[bodies[path]]["required"] if name != "action"] if path in bodies else []
        if request["method"] != ("GET" if get else "POST"):
            status = 405
        elif any(not body.get(name) for name in required):
            status = 400
        elif path in ("/ticket/close", "/ticket/reopen") and body["ticket_id"] not in opened:
            status = 404
        elif get and path.startswith("/ticket/") and not path.endswith("/claims") and path.removeprefix("/ticket/") not in opened:
            status = 404
        else:
            status = 200
            if path == "/ticket/open":
                opened.add(body["ticket_id"])
        found.append({"name": request["name"], "status": status})
    return found


if "--faults" in sys.argv:
    broken = measured(Path(sys.argv[sys.argv.index("--faults") + 1]).read_text(encoding="utf-8"))
    print("\n".join(broken) or "every measured index keeps a whole log")
    sys.exit(1 if broken else 0)
computed = {"append": appended(), "routes": answers()}
if "--write" in sys.argv:
    EXPECTED.write_text(json.dumps(computed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print("written")
else:
    stale = [name for name, value in computed.items() if load(EXPECTED)[name] != value]
    print(f"differs: {stale}" if stale else f"{len(computed['routes'])} routes and the appended log agree")
    sys.exit(1 if stale else 0)
