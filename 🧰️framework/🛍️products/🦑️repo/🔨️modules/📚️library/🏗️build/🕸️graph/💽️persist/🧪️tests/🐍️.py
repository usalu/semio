"""Independent oracle of the persisted facts and sealed plans: for the fixture (argv[1]) it prints the digest of every row case, the plan digest of the seal and the closure of every closure case, computed from the vectors alone with hashlib and its own canonical JSON."""
import hashlib
import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))


def order(text):
    return text.encode("utf-16-be")


def canonical(value):
    if isinstance(value, dict):
        return "{" + ",".join(json.dumps(key, ensure_ascii=False) + ":" + canonical(value[key]) for key in sorted(value, key=order)) + "}"
    if isinstance(value, list):
        return "[" + ",".join(canonical(item) for item in value) + "]"
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def row_digest(rows):
    ordered = sorted(rows, key=lambda row: order(row["kind"] + "\0" + row["path"]))
    return sha(canonical([[row["kind"], row["path"], row["fact"]] for row in ordered]))


def plan_digest(seal):
    owners = sorted(seal["owners"], key=lambda row: (order(row["owner"]), order(row["question"])))
    return sha(canonical([fixture["format"], seal["sourceDigest"], fixture["registryDigest"], seal["membershipDigest"], [[row["owner"], row["question"], row["recordSha"]] for row in owners]]))


def closure(case):
    reach, seen, stack = case["reach"], set(), list(case["roots"])
    while stack:
        name = stack.pop()
        if name in seen:
            continue
        if name not in reach:
            return "refused"
        seen.add(name)
        stack.extend(reach[name])
    return sorted(seen, key=order)


def builder(case):
    usable = [row for row in case["workers"] if row["liveness"] in ("ready", "execute-only")]
    if not usable:
        return "g1-server"
    size = lambda row: row.get("totalMegabytes", row.get("availableMegabytes", 0))
    return sorted(usable, key=lambda row: (-size(row), order(row["origin"])))[0]["origin"]


print(json.dumps({
    "builders": [builder(case) for case in fixture["builders"]],
    "rowDigests": [row_digest(case["rows"]) for case in fixture["rowDigestCases"]],
    "fixtureRows": row_digest(fixture["rows"]),
    "plan": plan_digest(fixture["seal"]),
    "closures": [closure(case) for case in fixture["closures"]],
}, ensure_ascii=False))
