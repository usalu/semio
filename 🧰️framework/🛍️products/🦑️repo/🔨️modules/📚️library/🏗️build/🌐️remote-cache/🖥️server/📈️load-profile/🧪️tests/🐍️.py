"""📈️ Independent model of the load profile: per class the latency percentiles (nearest rank ceil(p/100 * n) of the sorted values, reported as the upper edge of the histogram bucket that holds it but never above the largest value of the class (which also answers for the open last bucket)), the statuses, the number of 503 and 507 answers, the peaks of running and queued requests and the p95 of the queue wait. Reads the vectors file named by argv[1] and the schema named by argv[2], writes the summary of every case as JSON.
Das unabhängige Modell des Lastprofils."""
import json
import math
import sys


def percentile(values, percent, edges):
    if not values:
        return 0
    ordered = sorted(values)
    rank = max(1, math.ceil(percent / 100 * len(ordered)))
    value = ordered[rank - 1]
    for edge in edges:
        if value <= edge:
            return min(edge, ordered[-1])
    return ordered[-1]


def summary(samples, policy):
    edges = policy["latencyEdgesMilliseconds"]
    classes = {}
    for klass in sorted({s["klass"] for s in samples}):
        values = [s["milliseconds"] for s in samples if s["klass"] == klass]
        classes[klass] = {"count": len(values), "percentiles": {"p%d" % p: percentile(values, p, edges) for p in policy["percentiles"]}, "maximum": max(values)}
    statuses = {}
    for s in samples:
        statuses[str(s["status"])] = statuses.get(str(s["status"]), 0) + 1
    return {
        "count": len(samples),
        "classes": classes,
        "statuses": statuses,
        "refused": sum(1 for s in samples if s["status"] in (503, 507)),
        "peakActive": max([s["active"] for s in samples] or [0]),
        "peakQueued": max([s["queued"] for s in samples] or [0]),
        "waitP95": percentile([s["waitedMilliseconds"] for s in samples], 95, edges),
    }


cases = json.load(open(sys.argv[1]))["cases"]
policy = json.load(open(sys.argv[2]))["definitions"]["Policy"]["const"]
json.dump([summary(case["samples"], policy) for case in cases], sys.stdout)
