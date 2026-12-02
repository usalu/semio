import json, os, sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))
live, me = int(sys.argv[2]), int(sys.argv[3])


def alive(pid):
    try:
        os.kill(pid, 0)
        return True
    except PermissionError:
        return True
    except OSError:
        return False


def decide(owner, reentrant):
    pid = {"none": None, "dead": 999999, "corrupt": None, "live": live, "self": me}[owner]
    if pid is None or not alive(pid):
        return "taken"
    return "taken" if pid == me and reentrant else "busy"


print(json.dumps({row["name"]: decide(row["owner"], row["reentrant"]) for row in fixture["scenarios"]}, ensure_ascii=False, sort_keys=True))
