"""🧱️ Stands beside open-for-units.py and ends that watcher, which then sets the mark itself, when one of these holds: the machine's readiness record names the stage `dependencies` as failing; its partition `d` has lost its image (receipt `missing`, or backing `image` and not mounted); two sync rounds in a row take <seconds> or longer; swap is above <MB>. All but the rounds need two readings 10 s apart. Ends with the watcher. Usage: python3 -I close-early.py <worker> <process number of the watcher> <log> <round seconds> <swap MB>; --test runs its cases."""
import json, os, signal, sys, time

STAGE = "dependencies"


def failing(record):
    degraded = record.get("degraded") or {}
    held = [row.get("stage") for row in record.get("holds") or []]
    named = [degraded.get("stage"), *held, *(degraded.get("missing") or []), *(degraded.get("skippedStages") or [])]
    return record.get("state") != "ready" and record.get("stage") == STAGE or STAGE in named


def lost(partitions):
    store = next((row.get("store") or {} for row in partitions if row.get("name") == "d"), {})
    return store.get("receipt") == "missing" or store.get("backing") == "image" and store.get("mounted") is False


class Judge:
    def __init__(self, longest, swap):
        self.longest, self.swap, self.count, self.slow, self.last = longest, swap, {}, 0, None

    def why(self, ready, turn, swapped, partitions):
        if turn != self.last:
            self.last, self.slow = turn, self.slow + 1 if turn / 1000 >= self.longest else 0
        for reason, holds in (("the partition d has lost its image", lost(partitions)), ("its readiness record shows the stage dependencies failing", failing(ready)), (f"swap above {self.swap:.0f} MB", swapped > self.swap)):
            self.count[reason] = self.count.get(reason, 0) + 1 if holds else 0
            if self.count[reason] >= 2:
                return reason
        return f"two sync rounds in a row of {self.longest:.0f} s or longer" if self.slow >= 2 else None


def test():
    good = {"state": "ready", "stage": None, "degraded": {"stage": "native", "missing": None, "skippedStages": ["tools"]}, "holds": [{"stage": "native"}]}
    bad = {"state": "backoff", "stage": STAGE}
    row = lambda **store: [{"name": "c", "store": {"receipt": "missing", "backing": "none", "mounted": False}}, {"name": "d", "store": store}]
    image, folder = row(receipt="readable", backing="image", mounted=True), row(receipt="readable", backing="folder", mounted=False)
    assert not failing(good) and failing(bad) and failing({"state": "ready", "degraded": {"stage": STAGE}}) and failing({"state": "ready", "holds": [{"stage": STAGE}]})
    assert not lost(image) and not lost(folder) and lost(row(receipt="readable", backing="image", mounted=False)) and lost(row(receipt="missing", backing="none", mounted=False))
    judge = Judge(200, 6000)
    assert [judge.why(good, *step, image) for step in ((210000, 1), (210000, 1), (90000, 1), (205000, 6100), (80000, 5000))] == [None] * 5
    assert judge.why(good, 201000, 1, image) is None and "two sync rounds" in judge.why(good, 202000, 1, image)
    for word, step in (("swap", (good, 1, 6001, folder)), ("dependencies", (bad, 1, 1, image)), ("lost its image", (good, 1, 1, row(receipt="missing")))):
        judge = Judge(200, 6000)
        assert judge.why(*step) is None and word in judge.why(*step)
    print("all pass")


def main(worker, pid, log, longest, swap):
    judge, base = Judge(float(longest), float(swap)), f"/Users/Shared/semio-store/v1/origins/{worker}/"

    def load(name):
        with open(base + name, encoding="utf8") as handle:
            return json.load(handle)

    while True:
        try:
            os.kill(int(pid), 0)
        except OSError:
            return
        try:
            reason = judge.why(load("ready.json"), load("activity.json")["turnMs"], load("memory.json")["host"]["swapUsedMegabytes"], load("partitions.json")["partitions"])
        except (OSError, ValueError, KeyError):
            reason = None
        if reason:
            with open(log, "a", encoding="utf8") as handle:
                handle.write(time.strftime("%Y-%m-%dT%H:%M:%S ") + f"{reason}: ends the watcher\n")
            os.kill(int(pid), signal.SIGTERM)
            return
        time.sleep(10)


test() if sys.argv[1:] == ["--test"] else main(*sys.argv[1:])
