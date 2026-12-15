import itertools, json, sys

F = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job/🧪️tests/🧫️fixtures/🛡️solver-limits/🔣️.json"
R = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/⚙️engine/🎰️restart/🧪️tests/🧫️fixtures/🔣️.json"
fx = json.load(open(F))
free, cycle = fx["graph"]["freeNodes"], fx["graph"]["cycleNodes"]


def luby(i):
    k = 1
    while (1 << k) - 1 < i:
        k += 1
    return 1 << (k - 1) if i == (1 << k) - 1 else luby(i - (1 << (k - 1)) + 1)


def budget(schedule, attempt):
    if schedule is None:
        return None
    (name, value), = schedule.items()
    if name == "fixed":
        return value
    if name == "luby":
        return luby(attempt + 1) * value
    return int(value["base"] * value["factor"] ** attempt)


def colorable():
    return any(all(c[i] != c[(i + 1) % cycle] for i in range(cycle)) for c in itertools.product((0, 1), repeat=cycle))


def simulate_clean(cfg):
    """Independent chronological-DFS model: a decision is popped per contradiction; flipping a free node keeps the search going, flipping a cycle node conflicts at once."""
    assert not colorable()
    max_backtracks = cfg.get("maxBacktracks")
    schedule = cfg.get("restart")
    max_attempts = cfg.get("maxAttempts", 1)
    attempt = attempt_bt = total = assigned = 0
    stack = []
    while True:
        stack.extend(range(assigned, free))
        stack.append("cycle")
        assigned = free
        while True:
            if not stack:
                return "unsatisfiable", attempt + 1, total + 1
            if max_backtracks is not None and total >= max_backtracks:
                return "backtrack-budget-exhausted", attempt + 1, total
            b = budget(schedule, attempt)
            if b is not None and attempt_bt >= b:
                if attempt + 1 < max_attempts:
                    attempt, attempt_bt, stack, assigned = attempt + 1, 0, [], 0
                    break
                return "attempts-exhausted", attempt + 1, total
            total += 1
            attempt_bt += 1
            top = stack.pop()
            if top == "cycle":
                continue
            assigned = top + 1
            break


assert not colorable()
rl = json.load(open(R))
assert rl["luby"] == [luby(i + 1) for i in range(len(rl["luby"]))]
bad = 0
for case in fx["cases"]:
    got = simulate_clean(case["config"])
    want = (case["failure"]["kind"], case["failure"]["attempts"], case["failure"]["backtracks"])
    ok = got == want
    bad += not ok
    print("OK " if ok else "BAD", case["id"], got, want)
sys.exit(1 if bad else 0)
