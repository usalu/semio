"""🛠️ Independent Python oracle of the post-link grant (standard library only): without recorded peaks min(budget, ceil(base + perMegabyte * input / MiB)) MiB; with them max(ceil(1.15 * R7 quantile 0.95 of the peaks), 256 MiB, base MiB), never capped. usage: 🐍️.py <vectors.json> prints a JSON list of grants in bytes, one per case."""
import json, math, sys

MIB = 1048576
TOOLS = {"wasm-bindgen": (512, 24), "wasm-opt": (768, 32), "wasm-tools": (384, 12)}

def quantile(values, q):
    values = sorted(values)
    position = (len(values) - 1) * q
    low = math.floor(position)
    high = min(low + 1, len(values) - 1)
    return values[low] + (position - low) * (values[high] - values[low])

def grant(case, budget):
    base, per = TOOLS[case["tool"]]
    if not case["peaksMegabytes"]:
        return min(budget, math.ceil(base + per * case["inputBytes"] / MIB)) * MIB
    peaks = [value * MIB for value in case["peaksMegabytes"]]
    return max(math.ceil(1.15 * quantile(peaks, 0.95)), 256 * MIB, base * MIB)

document = json.load(open(sys.argv[1]))
print(json.dumps([grant(case, document["budgetMegabytes"]) for case in document["cases"]]))
