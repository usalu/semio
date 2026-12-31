"""🧱️ Stands beside open-for-units.py and ends that watcher, which then sets the mark itself, when one of these holds: the machine's readiness record names the stage `dependencies` as failing (two readings 30 s apart); two sync rounds in a row take <seconds> or longer; swap is above <MB> in two readings. Ends with the watcher. Usage: python3 -I close-when-dependencies-fail.py <worker> <process number of the watcher> <log> [<round seconds> [<swap MB>]]; --test runs its cases."""
import json, os, signal, sys, time

STAGE = "dependencies"


def failing(record):
    degraded = record.get("degraded") or {}
    held = [row.get("stage") for row in record.get("holds") or []]
    named = [degraded.get("stage"), *held, *(degraded.get("missing") or []), *(degraded.get("skippedStages") or [])]
    return record.get("state") != "ready" and record.get("stage") == STAGE or STAGE in named


class Judge:
    def __init__(self, longest, swap):
        self.longest, self.swap, self.failed, self.high, self.slow, self.last = longest, swap, 0, 0, 0, None

    def why(self, ready, turn, swapped):
        self.failed = self.failed + 1 if failing(ready) else 0
        self.high = self.high + 1 if swapped > self.swap else 0
        if turn != self.last:
            self.last, self.slow = turn, self.slow + 1 if turn / 1000 >= self.longest else 0
        if self.failed >= 2:
            return "its readiness record shows the stage dependencies failing"
        if self.slow >= 2:
            return f"two sync rounds in a row of {self.longest:.0f} s or longer"
        if self.high >= 2:
            return f"swap above {self.swap:.0f} MB"


if sys.argv[1:] == ["--test"]:
    good, bad = {"state": "ready", "stage": None, "degraded": {"stage": "native", "missing": None, "skippedStages": ["tools"]}, "holds": [{"stage": "native"}]}, {"state": "backoff", "stage": STAGE}
    assert not failing(good) and failing(bad)
    assert failing({"state": "ready", "degraded": {"stage": STAGE}}) and failing({"state": "ready", "holds": [{"stage": STAGE}]})
    judge = Judge(200, 6000)
    assert [judge.why(good, *row) for row in ((210000, 1), (210000, 1), (90000, 1), (205000, 6100), (80000, 5000))] == [None] * 5, "one slow round read twice, one high swap"
    assert judge.why(good, 201000, 1) is None and "two sync rounds" in judge.why(good, 202000, 1)
    judge = Judge(200, 6000)
    assert judge.why(good, 1, 6001) is None and "swap" in judge.why(good, 1, 6001)
    judge = Judge(200, 6000)
    assert judge.why(bad, 1, 1) is None and "dependencies" in judge.why(bad, 1, 1)
    print("all pass")
    sys.exit(0)

worker, pid, log = sys.argv[1], int(sys.argv[2]), sys.argv[3]
judge = Judge(float(sys.argv[4]) if len(sys.argv) > 4 else 240, float(sys.argv[5]) if len(sys.argv) > 5 else 6000)
base = f"/Users/Shared/semio-store/v1/origins/{worker}/"


def load(name):
    with open(base + name, encoding="utf8") as handle:
        return json.load(handle)


while True:
    try:
        os.kill(pid, 0)
    except OSError:
        break
    try:
        reason = judge.why(load("ready.json"), load("activity.json")["turnMs"], load("memory.json")["host"]["swapUsedMegabytes"])
    except (OSError, ValueError, KeyError):
        reason = None
    if reason:
        with open(log, "a", encoding="utf8") as handle:
            handle.write(time.strftime("%Y-%m-%dT%H:%M:%S ") + f"{reason}: ends the watcher\n")
        os.kill(pid, signal.SIGTERM)
        break
    time.sleep(10)
