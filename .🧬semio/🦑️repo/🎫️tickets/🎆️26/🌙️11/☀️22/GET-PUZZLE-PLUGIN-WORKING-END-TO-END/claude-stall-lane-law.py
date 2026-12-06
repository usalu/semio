"""🧮️ Language-agnostic law: a partial lend needing `steps` paid items finishes under a small per-turn grant only when pageless turns keep durable progress."""
import sys

def acquire(steps, grant, cancel_on_pageless, turns=200):
    done = 0
    for turn in range(turns):
        page = turn % 2 == 0
        if not page and cancel_on_pageless and done:
            done = 0
            continue
        if not page:
            continue
        done += grant
        if done >= steps:
            return turn
    return None

for steps in (3, 7, 40):
    for grant in (1, 2):
        assert acquire(steps, grant, False) is not None, (steps, grant)
        if steps > grant:
            assert acquire(steps, grant, True) is None, (steps, grant)
print("ok")
