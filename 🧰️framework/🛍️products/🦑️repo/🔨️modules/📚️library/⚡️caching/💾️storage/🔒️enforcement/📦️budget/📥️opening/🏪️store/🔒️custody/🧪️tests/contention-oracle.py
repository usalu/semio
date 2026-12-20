import json, pathlib, sys
here = pathlib.Path(__file__).parent
corpus = json.loads((here / "contention.json").read_text())
rule = json.loads((here.parent / "contention.json").read_text())["transientRetry"]
delay, expected = rule["initialMilliseconds"], []
for _ in corpus["delays"]:
    expected.append(delay)
    delay = min(delay * 2, rule["maximumMilliseconds"])
if expected != corpus["delays"]:
    sys.exit(f"oracle {expected} differs from vector {corpus['delays']}")
print("contention vectors agree with the oracle")
