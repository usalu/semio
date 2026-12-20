"""🪟️ Independent model of the window of seen nonces: an entry remembered at time t belongs to the bucket floor((t + lifetime) / width) and is gone as soon as the clock reaches the end of that bucket, (bucket + 1) * width; a key that is held is a replay, a table that holds `maximum` entries is full, anything else is fresh and is remembered. Reads the vectors file named by argv[1] and writes the verdicts of every case as a JSON list of lists.
Das unabhängige Modell des Fensters gesehener Nonces."""
import json
import sys


def run(case, policy):
    width = case.get("bucketMilliseconds", policy["bucketMilliseconds"])
    maximum = case.get("maximumNonces", policy["maximumNonces"])
    lifetime = case["lifetimeMilliseconds"]
    held = {}
    verdicts = []
    for step in case["steps"]:
        now = step["at"]
        held = {key: end for key, end in held.items() if end > now}
        if step["key"] in held:
            verdicts.append("replay")
        elif len(held) >= maximum:
            verdicts.append("full")
        else:
            held[step["key"]] = ((now + lifetime) // width + 1) * width
            verdicts.append("fresh")
    return verdicts


data = json.load(open(sys.argv[1]))
policy = json.load(open(sys.argv[2]))["definitions"]["Policy"]["const"]
json.dump([run(case, policy) for case in data["cases"]], sys.stdout)
