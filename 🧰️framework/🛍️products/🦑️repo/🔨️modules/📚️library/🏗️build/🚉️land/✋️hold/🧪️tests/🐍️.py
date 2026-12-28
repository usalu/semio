"""Independent reading of a held landing: what it does next and whether the change journal vouches for the held time."""
import json
import sys


def step(row):
    if row["nowMs"] >= row["untilMs"]:
        return "expired"
    return "apply" if row["released"] == row["nonce"] else "wait"


def blind(row):
    journal = row["journal"]
    if not journal or not row["open"]:
        return True
    return any(f"{origin}/{segment}" not in row["segments"] for origin, segment in journal.items())


def main():
    request = json.load(sys.stdin)
    json.dump({"steps": [step(row) for row in request["steps"]], "blind": [blind(row) for row in request["journals"]]}, sys.stdout)


main()
