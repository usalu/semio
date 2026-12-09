import json
import os
import sys


def step(state, now, token, behind, stale):
    if behind is None or behind == 0 or state[0] != token:
        return (token, now), False
    return state, now - state[1] >= stale


def main():
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧫️fixtures", "🔣️.json")
    with open(path, encoding="utf8") as handle:
        fixture = json.load(handle)
    failures = []
    for sequence in fixture["sequences"]:
        state = (None, 0)
        for row in sequence["steps"]:
            state, stalled = step(state, row["now"], row["token"], row["behind"], fixture["staleMs"])
            if stalled != row["stalled"]:
                failures.append(f'{sequence["id"]} at {row["now"]}: expected {row["stalled"]}, got {stalled}')
    if failures:
        print("\n".join(failures))
        sys.exit(1)
    print(f'{sum(len(item["steps"]) for item in fixture["sequences"])} steps agree')


main()
