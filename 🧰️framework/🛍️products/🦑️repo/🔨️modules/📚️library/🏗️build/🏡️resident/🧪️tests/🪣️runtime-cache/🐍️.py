"""🪣️ Independent oracle of the runtime cache eviction: recomputes the budget and the entries to evict of `../🧫️fixtures/🪣️runtime-cache-eviction.json` from stdin-free plain Python; exits 1 and prints the first disagreement."""
import json, pathlib, sys

FIXTURE = pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures" / "🪣️runtime-cache-eviction.json"


def budget(i):
    share = i["totalBytes"] * i["maximumBasisPoints"] // 10000
    return max(0, min(share, i["cacheBytes"] + i["availableBytes"] - i["reserveBytes"]))


def evict(i):
    key = lambda e: (e["mtimeMs"], e["directory"], e["name"])
    out, kept = [], []
    for d in sorted({e["directory"] for e in i["entries"]}):
        group = sorted((e for e in i["entries"] if e["directory"] == d), key=key)
        cut = max(0, len(group) - i["keepNewest"])
        for n, e in enumerate(group):
            (out if n < cut and not e["inUse"] else kept).append(e)
    out.sort(key=key)
    total = sum(e["bytes"] for e in kept) + i["incomingBytes"]
    for e in sorted((e for e in kept if not e["inUse"]), key=key):
        if total <= i["budgetBytes"]:
            break
        out.append(e)
        total -= e["bytes"]
    return [e["directory"] + "/" + e["name"] for e in out]


def main():
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    result = {"budgets": [budget(r["input"]) for r in fixture["budgets"]], "cases": [evict(r["input"]) for r in fixture["cases"]]}
    json.dump(result, sys.stdout)


main()
