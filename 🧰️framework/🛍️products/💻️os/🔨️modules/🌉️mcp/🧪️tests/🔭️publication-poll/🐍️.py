"""🐍️ Independent model of when a serving launch admits its publication again: states the running count of admissions after every step of every case, without any of the launcher's code."""
import json, sys

WAITS = (15, 60, 240, 900)


def counts(steps):
    world = settled = 0
    tried = running = None
    now = retry_at = failures = admissions = 0
    held = refusing = unusable = False
    found = []

    def look():
        nonlocal running, admissions
        if running is not None or world == settled or (world == tried and now < retry_at):
            return
        if unusable:
            running = world
            finish(refused=True)
            return
        running = world
        admissions += 1
        if not held:
            finish()

    def finish(refused=False):
        nonlocal running, settled, tried, retry_at, failures
        seen, running = running, None
        if refusing or refused:
            tried, retry_at = world, now + WAITS[min(failures, len(WAITS) - 1)]
            failures += 1
            return
        failures, settled = 0, seen
        look()

    for step in steps:
        kind, amount = step[0], step[1] if len(step) > 1 else 1
        if kind in ("binary", "program", "head", "catalog", "model"):
            world += 1
        elif kind == "restart":
            look()
        elif kind in ("unusable", "usable"):
            unusable = kind == "unusable"
            world += 1
        elif kind in ("poll", "events"):
            for _ in range(amount):
                look()
        elif kind == "wait":
            now += amount
        elif kind == "hold":
            held = True
        elif kind == "release":
            held = False
            finish()
        else:
            refusing = kind == "refuse"
        found.append(admissions)
    return found


table = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps({case["name"]: counts(case["steps"]) for case in table["cases"]}))
