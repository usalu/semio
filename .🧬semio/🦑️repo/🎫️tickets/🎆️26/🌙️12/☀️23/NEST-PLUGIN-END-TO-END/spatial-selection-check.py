from pathlib import Path
from bisect import bisect_left
import json
import time

fixture = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*viewer/*scene/*tests/*fixtures/*.json"))
data = json.loads(fixture.read_text())
case = data["selection"]
pages = data["waitingPages"]
waiting_pages = [f"a#{i}" for i in range(2, pages["quantity"])]
assert (len(waiting_pages) + 199) // 200 == pages["pageCount"]
assert waiting_pages[200] == pages["pageOneFirst"]
assert waiting_pages[400:] + ["a#2"] == pages["lastWithSelection"]
remaining = [f"a#{i}" for i in range(pages["consumedThrough"] + 1, pages["quantity"])]
assert (len(remaining) + 199) // 200 == pages["remainingPageCount"]
assert remaining[200:] == pages["clamped"]

def selected(rows, waiting, ids, quantity, indexed):
    out = list(waiting)
    taken = set(rows)
    known = set(waiting)
    for key in sorted(set(ids)):
        part, copy = key
        if part == "a" and copy < quantity and (key not in taken if indexed else key not in rows) and (key not in known if indexed else key not in out):
            out.append(key)
            known.add(key)
    return out

ids = []
for value in case["ids"]:
    try:
        part, copy = value.rsplit("#", 1)
        ids.append((part, int(copy)))
    except ValueError:
        pass
rows = [("a", 0), ("a", 1)]
waiting = [("a", i) for i in range(2, 202)]
result = selected(rows, waiting, ids, case["quantity"], True)
assert [f"{part}#{copy}" for part, copy in result[-3:]] == case["stagedTail"]
assert result == selected(rows, waiting, ids, case["quantity"], False)
rows = [("a", i) for i in range(10000)]
waiting = [("a", i) for i in range(10000, 10200)]
ids = [("a", i) for i in range(20000)]
start = time.perf_counter(); old = selected(rows, waiting, ids, 20000, False); old_time = time.perf_counter() - start
start = time.perf_counter(); new = selected(rows, waiting, ids, 20000, True); new_time = time.perf_counter() - start
assert old == new and len(new) == 10000 and len(set(new)) == len(new)
print(f"20,000 identities: linear {old_time:.3f}s; indexed {new_time:.3f}s; identical order")
