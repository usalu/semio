from itertools import combinations


def interleavings(left, right):
    for indices in combinations(range(len(left) + len(right)), len(left)):
        indices = set(indices)
        a, b = iter(left), iter(right)
        yield [next(a) if i in indices else next(b) for i in range(len(left) + len(right))]


def simulate(steps, guarded, corrupt=False):
    owner = None
    batch = False
    blob = True
    scanned = False
    invalid = False
    published = False
    for step in steps:
        actor, action = step.split(":")
        if action == "acquire":
            if guarded and owner is not None:
                return None
            owner = actor
        elif action == "release":
            owner = None
        elif action == "ensure":
            if not blob:
                return False
        elif action == "batch":
            batch = True
        elif action == "append":
            published = True
        elif action == "scan":
            invalid = corrupt
            scanned = batch
        elif action == "delete" and not invalid and not scanned:
            blob = False
    return published and not blob


publisher = ["p:acquire", "p:ensure", "p:batch", "p:append", "p:release"]
collector = ["c:acquire", "c:scan", "c:delete", "c:release"]
orders = list(interleavings(publisher, collector))
legacy = [s for s in orders if simulate(s, False)]
assert legacy and any(s.index("c:scan") < s.index("p:batch") < s.index("c:delete") for s in legacy)
accepted = [s for s in orders if simulate(s, True) is not None]
assert accepted and not any(simulate(s, True) for s in accepted)
assert not any(simulate(s, True, True) for s in accepted)
print(f"{len(orders)} schedules; {len(legacy)} unsafe without custody; {len(accepted)} serialized schedules safe; corrupt inventory refuses deletion")
