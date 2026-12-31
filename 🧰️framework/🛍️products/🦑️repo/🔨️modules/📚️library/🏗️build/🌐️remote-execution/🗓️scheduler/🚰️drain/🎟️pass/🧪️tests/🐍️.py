"""🐍️ Independent model of the one-job pass: walks the steps of each case and states what every pass request and every job gets, without any of the scheduler's code; the name of a row is checked with the hashes of the standard library."""
import hashlib, json, sys

MAXIMUM_SECONDS = 600


def walk(table, steps):
    now, marks, passes, held, opened, used, running, found = 0, {}, {}, set(), set(), set(), {}, []
    for step in steps:
        action, origin = step["do"], step.get("origin")
        marked = lambda name: name in marks and marks[name][1] > now
        if action == "at":
            now = step["seconds"]
        elif action == "mark":
            marks[origin] = (now, now + step["seconds"])
        elif action == "clear":
            marks.pop(origin, None)
        elif action == "hold":
            held.add(step["klass"])
        elif action == "open":
            opened.add((step["klass"], step["origin"]))
        elif action == "restart":
            running = {}
        elif action == "done":
            running = {name: job for name, job in running.items() if job != step["job"]}
        elif action == "pass":
            seconds = step["minutes"] * 60
            if not 0 < seconds <= MAXIMUM_SECONDS:
                found.append("span")
            elif not marked(origin):
                found.append("loose")
            elif not table["workers"][origin]:
                found.append("unread")
            else:
                passes[origin] = (step["token"], now, min(now + seconds, marks[origin][1]))
                found.append("issued")
        else:
            pin, token, klass = step["pin"], step.get("token"), "test-file" if step["kind"] in ("test", "checkout") else None
            held_back, shut = klass in held, marked(pin)
            row = passes.get(pin)
            passing = (shut and row is not None and row[0] == token and row[1] >= marks[pin][0] and row[2] > now and token not in used
                       and step["kind"] in ("operation", "test") and step["by"] == table["hub"] and table["workers"][pin] and pin not in running)
            if held_back and not ((klass, pin) in opened and (passing or not shut)):
                found.append("held")
            elif shut and not passing:
                found.append("drained")
            else:
                if passing:
                    used.add(token)
                    running[pin] = step["job"]
                found.append("assigned")
    return found


table = json.load(open(sys.argv[1], encoding="utf-8"))
vector = table["vector"]
digest = hashlib.sha256(vector["token"].encode()).hexdigest()[:32]
print(json.dumps({"mark": f"pass.{vector['origin']}.{digest}", "cases": {case["id"]: walk(table, case["steps"]) for case in table["cases"]}}))
