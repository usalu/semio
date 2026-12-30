"""Validate the portable native admission fixture with a reference model."""
import json
from pathlib import Path, PurePosixPath
import re

FIXTURE = Path(__file__).with_name("native-layout-custody-fixture.json")
fields = ("cacheRoot", "lane", "pid", "startMs", "acquisition")


def custody(case):
    issued = case["issued"]
    if issued is None or re.fullmatch(r"[a-z0-9]{1,12}", issued["lane"]) is None:
        return "shared"
    root = PurePosixPath(case["cacheRoot"])
    build = PurePosixPath(case["buildDirectory"])
    if root != PurePosixPath(issued["cacheRoot"]) or build != root / "l" / issued["lane"]:
        return "shared"
    observed = case["observed"]
    if not observed or not observed["live"] or any(issued[key] != observed[key] for key in fields):
        return "lost"
    return "private"


def timeline(mode, events, bound):
    if mode == "lost":
        return {"outcome": "custody-lost", "starts": 0}
    assert [time for time, _ in events] == sorted({time for time, _ in events})
    for time, event in events:
        if event == "cancelled":
            return {"outcome": "cancelled", "starts": 0}
        if event == "claim-lost" and mode == "private":
            return {"outcome": "custody-lost", "starts": 0}
        if mode == "shared" and time >= bound:
            return {"outcome": "tempfail", "starts": 0}
        if event == "admitted":
            return {"outcome": "compiled", "starts": 1}
    raise AssertionError("Timeline has no terminal event")


def abandoned_attempt(row):
    permitted = {"temporary-admission", "authenticated-warden-descendant"}
    eligible = row["unpublished"] and row["drained"] and not row["cancelled"]
    failures = set(row["failureKinds"])
    return "retry" if eligible and failures and failures <= permitted else "stop"


def compare(rows, evaluate):
    results = {}
    for row in rows:
        result = evaluate(row)
        assert result == row["expected"], (row["name"], result, row["expected"])
        assert row["name"] not in results, row["name"]
        results[row["name"]] = result
    return results


def main():
    data = json.loads(FIXTURE.read_text(encoding="utf-8"))
    classifications = compare(data["classifications"], lambda row: custody(data["scenario"] | row["changes"]))
    timelines = compare(data["timelines"], lambda row: timeline(
        classifications[row["classification"]], row["events"], data["sharedWaitMilliseconds"]
    ))
    outcomes = compare(data["mixedOutcomes"], abandoned_attempt)
    print(json.dumps({"classifications": classifications, "timelines": timelines, "mixedOutcomes": outcomes}))


if __name__ == "__main__":
    main()
