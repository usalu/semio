"""Independent Python implementation of the disk reservations: reads the cases from stdin and prints the projection, the bytes queued ahead, the target key, the growth share and the grown projection of each."""
import json
import math
import sys


def projection(case, policy):
    history = next((rows for rows in (case.get("keyHistoryBytes"), case.get("siblingHistoryBytes")) if rows), [])
    ceiling = math.inf if "imageCapacityBytes" not in case else case["imageCapacityBytes"] * policy["maximumImageSharePercent"] // 100
    learned = case["expectedBytes"] if not history else -(-sorted(history)[len(history) // 2] * policy["projectionPercent"] // 100)
    return int(min(learned, ceiling))


def package_key(case):
    parts = case["key"].split("|")
    if len(parts) < 6:
        return None
    packages = [name for name in parts[4].split(",") if name.startswith(("-p=", "--package="))]
    return None if not packages else "|".join(parts[:4] + [",".join(packages), ""])


def ahead(case, policy):
    me = case["self"]
    rows = sorted((r for r in case["rows"] if r["image"] == me["image"] and r["id"] != me["id"] and (r["atMs"], r["id"]) < (me["atMs"], me["id"]) and r["id"] not in case["dead"]), key=lambda r: (r["atMs"], r["id"]))
    if not rows:
        return {"aheadBytes": 0, "rows": 0}
    used = case.get("usedNowBytes")

    def take(group):
        if not group:
            return 0
        grown = 0 if used is None else max(0, used - min(r["usedAtAdmissionBytes"] for r in group))
        return max(0, sum(r["projectedBytes"] for r in group) - grown)

    whole = {"aheadBytes": take(rows), "rows": len(rows)}
    mark, need = case.get("backfill"), me.get("projectedBytes")
    if mark is None or need is None:
        return whole
    kept = [r for at, r in enumerate(rows) if not ("startedMs" not in r and r["projectedBytes"] > need and mark["nowMs"] - r["atMs"] < policy["backfillAgingMilliseconds"] and mark["freeBytes"] - take(rows[:at]) < mark["hardBytes"] + r["projectedBytes"])]
    if len(kept) == len(rows):
        return whole
    left = take(kept)
    return {"aheadBytes": left, "rows": len(kept)} if mark["freeBytes"] - left >= mark["hardBytes"] + need else whole


VALUES = {"-p", "--package", "--exclude", "--bin", "--test", "--example", "--bench", "--features", "-F", "--target", "--manifest-path", "--projects", "--targets"}
IGNORED = {"--color", "--config", "-Z", "--message-format", "--jobs", "-j", "--target-dir", "--lockfile-path"}
FLAGS = {"--workspace", "--all", "--lib", "--bins", "--tests", "--examples", "--benches", "--all-targets", "--all-features", "--no-default-features", "--no-run", "--doc"}


def target(case):
    args, op = case["args"], case["operation"]
    if op == "cargo" and args[:1] == ["cargo"] and "--" in args:
        tokens = args[args.index("--") + 1:]
    else:
        tokens = args[1:] if args[:1] == [op] else args
    sub, profile, picked, at = "", "dev", set(), 0
    while at < len(tokens):
        token = tokens[at]
        at += 1
        if token == "--":
            break
        name, inline = (token.split("=", 1) + [None])[:2] if token.startswith("--") and "=" in token else (token, None)
        if name in ("--release", "-r"):
            profile = "release"
        elif name == "--profile":
            if inline is None and at < len(tokens):
                inline, at = tokens[at], at + 1
            profile = inline if inline is not None else profile
        elif name in VALUES:
            if inline is None:
                inline, at = (tokens[at], at + 1) if at < len(tokens) else ("", at)
            picked.add(name + "=" + inline)
        elif name in FLAGS:
            picked.add(name)
        elif name in IGNORED:
            at += 1 if inline is None else 0
        elif not token.startswith(("-", "+")) and sub == "":
            sub = token
    return "|".join([op, case.get("workspace", ""), sub, "profile=" + profile, ",".join(sorted(picked)), ",".join(sorted(set(case.get("targets", []))))])


def share(case):
    delta = case["deltaBytes"]
    return 0 if delta == 0 else (1 if delta > 0 else -1) * -(-abs(delta) // max(1, case["runningRows"]))


def grown(case, policy):
    if case["ownBytes"] < case["projectedBytes"]:
        return case["projectedBytes"]
    raised = -(-case["ownBytes"] * policy["projectionPercent"] // 100)
    return max(case["projectedBytes"], min(raised, case.get("imageCapacityBytes", math.inf)))


data = json.load(sys.stdin)
cases, policy = data["cases"], data["policy"]
print(json.dumps({"projection": [projection(c["input"], policy) for c in cases["projection"]], "ahead": [ahead(c["input"], policy) for c in cases["ahead"]], "target": [target(c["input"]) for c in cases["target"]], "share": [share(c["input"]) for c in cases["share"]], "grown": [int(grown(c["input"], policy)) for c in cases["grown"]], "packageKey": [package_key(c["input"]) for c in cases["packageKey"]]}))
