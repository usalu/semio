"""Independent oracle of the read budget verdict: python3 -I oracle.py <fixture.json> prints the verdict of every case (null = keep going) as JSON."""
import json, sys

document = json.load(open(sys.argv[1]))
limits = document["policy"]
out = []
for case in document["cases"]:
    if case["elapsedSeconds"] >= limits["maximumSeconds"]:
        out.append("time")
    elif case["residentMegabytes"] > limits["maximumMegabytes"]:
        out.append("memory")
    elif case["segmentSeconds"] >= limits["segmentSeconds"]:
        out.append("segment")
    else:
        out.append(None)
print(json.dumps(out))
