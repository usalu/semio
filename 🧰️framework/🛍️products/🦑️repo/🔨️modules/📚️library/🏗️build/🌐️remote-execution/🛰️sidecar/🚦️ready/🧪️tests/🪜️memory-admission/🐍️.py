"""🪜️ Python oracle of the memory admission of the readiness launcher: admit when the gate is open, wait while the warden holds or the low memory is younger than the wait maximum, start degraded after it when the free memory covers the bare floor (the floor without the learned need), else wait on.
@see ../../🟦️.ts (`readyMemoryAdmissionV1`)"""
import json
import sys


def verdict(row, maximum):
    if row["ok"]:
        return "admit"
    bare = row["available"] is None or row["available"] >= row["floor"] - row["need"]
    return "degraded" if not row["held"] and row["lowMilliseconds"] >= maximum and bare else "wait"


if __name__ == "__main__":
    document = json.load(open(sys.argv[1], encoding="utf-8"))
    json.dump([verdict(row, document["waitMaximumMilliseconds"]) for row in document["rows"]], sys.stdout)
