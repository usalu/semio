import json
import sys


def current(receipt, probe, maximum):
    if receipt is None or probe["fingerprint"] is None:
        return False
    if receipt["id"] != probe["id"] or receipt["pin"] != probe["pin"] or receipt["fingerprint"] != probe["fingerprint"]:
        return False
    age = probe["nowMs"] - receipt["verifiedAtMs"]
    return 0 <= age <= maximum


def main():
    fixture = json.load(sys.stdin)
    base = fixture["receipt"]
    out = []
    for row in fixture["rows"]:
        receipt = None if row["receipt"] is None else {**base, **row["receipt"]}
        probe = {"id": base["id"], "pin": base["pin"], "fingerprint": base["fingerprint"], **row["probe"]}
        out.append(current(receipt, probe, fixture["maximumAgeMilliseconds"]))
    print(json.dumps(out))


main()
