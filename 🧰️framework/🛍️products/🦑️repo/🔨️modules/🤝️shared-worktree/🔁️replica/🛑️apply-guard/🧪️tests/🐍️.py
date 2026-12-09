import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GIB = 2**30


def reserve(total):
    return 2 * GIB + min(8 * GIB, -(-total * 100 // 10000))


def gib(value):
    n = (value * 10 + GIB // 2) // GIB
    return f"{n // 10}.{n % 10}"


def judge(space, incoming):
    if space is None or not space["total"] > 0:
        return {"short": False, "reserve": 0, "message": ""}
    need = reserve(space["total"])
    short = space["free"] - max(0, incoming) < need
    message = ""
    if short:
        message = (f"Disk short: {gib(space['free'])} GiB free, {gib(need)} GiB must stay free; files from the store wait, deletions go on. / "
                   f"Platte knapp: {gib(space['free'])} GiB frei, {gib(need)} GiB müssen frei bleiben; Dateien aus dem Store warten, Löschungen laufen weiter.")
    return {"short": short, "reserve": need, "message": message}


def main():
    with open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8") as handle:
        fixture = json.load(handle)
    failed = []
    for case in fixture["cases"]:
        got = judge(case["space"], case["incoming"])
        if got != {key: case[key] for key in ("short", "reserve", "message")}:
            failed.append(case["name"])
    for name in failed:
        print("FAIL", name)
    print(f"{len(fixture['cases']) - len(failed)}/{len(fixture['cases'])} cases agree")
    sys.exit(1 if failed else 0)


main()
