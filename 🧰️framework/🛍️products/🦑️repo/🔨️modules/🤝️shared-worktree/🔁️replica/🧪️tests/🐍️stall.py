"""Independent model of the progress watchdog: a daemon in the run phase is ended when its completed-turn counter has not changed for the stall limit."""
import json
import sys


def stall_due(phase, progress_at, now, stall):
    return phase == "run" and stall > 0 and now - progress_at >= stall


def kill_at(beats, stall):
    seen, at = -1, None
    for now, turns in beats:
        if turns != seen:
            seen, at = turns, now
        elif stall_due("run", at, now, stall):
            return now
    return None


def main(path):
    table = json.load(open(path, encoding="utf8"))
    bad = [v["name"] for v in table["decisions"] if stall_due(v["phase"], v["progressAt"], v["now"], v["stall"]) != v["expected"]]
    bad += [v["name"] for v in table["sequences"] if kill_at(v["beats"], v["stall"]) != v["killAt"]]
    print(json.dumps({"ok": not bad, "bad": bad}))
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
