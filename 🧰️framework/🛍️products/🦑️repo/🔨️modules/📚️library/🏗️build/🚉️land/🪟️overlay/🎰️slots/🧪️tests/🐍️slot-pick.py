import itertools
import json
import sys

"""🎰️ Independent oracle: which slot a run takes, by brute force over every free/busy and warm/cold combination of three slots; the first free warm slot wins, else the first free one, else none."""


def pick(rows):
    for want_warm in (True, False):
        for name, busy, warm in rows:
            if not busy and warm == want_warm:
                return name
    return None


out = []
for bits in itertools.product([False, True], repeat=6):
    rows = [("warm-%d" % i, bits[2 * i], bits[2 * i + 1]) for i in range(3)]
    out.append({"states": [{"name": n, "busy": b, "warm": w} for n, b, w in rows], "pick": pick(rows)})
print(json.dumps(out))
