"""🚏️ Independent Python oracle (standard library only) of the queue command arithmetic: the pause before the next attempt, the completion rate over the last completions, the estimated wait of a position, and which operation verbs fall in which class. Prints the expected rows of the fixture as JSON."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
P = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf-8"))["definitions"]["Policy"]["const"]


def backoff(attempt):
    if attempt < 1 or attempt >= P["maximumAttempts"]:
        return 0
    table = P["backoffSeconds"]
    return table[min(attempt, len(table)) - 1]


def rate(times):
    window = sorted(times)[-P["rateWindow"]:]
    if len(window) < 2 or window[-1] - window[0] <= 0:
        return None
    return (len(window) - 1) * 60000 / (window[-1] - window[0])


def eta(position, per_minute):
    if per_minute is None or per_minute <= 0:
        return None
    return math.ceil(position * 60 / per_minute - 1e-9)


def klass(tokens):
    words = [t.strip() for t in tokens if t.strip()]
    verb = next((w for w in words if not w.startswith("-")), words[0])
    for name, row in P["classes"].items():
        if verb in row["verbs"]:
            return name, row["peakMegabytes"]
    return "compile", P["classes"]["compile"]["peakMegabytes"]


out = {
    "backoff": [backoff(a) for a in range(0, 9)],
    "rates": [rate(case) for case in FIX["completions"]],
    "etas": [eta(c["position"], rate(FIX["completions"][c["rate"]])) for c in FIX["etas"]],
    "classes": [list(klass(tokens)) for tokens in FIX["operations"]],
}
print(json.dumps(out))
