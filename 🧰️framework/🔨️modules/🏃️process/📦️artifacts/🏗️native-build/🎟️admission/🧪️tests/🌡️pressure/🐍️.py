"""🌡️ Independent Python oracle of the pressure rule, the trusted forecast and the forward-progress rule (standard library only), written from the prose: a unit ran under memory pressure when the host swapped while it ran or its charged peak exceeds 2 times its resident peak by at least 256 MiB; a forecast reads only rows not under pressure, keeps the last 8, drops every peak above 1.5 times the newest (the newest stays), takes the R7 95th percentile times 1.15 rounded up and never goes below 256 MiB; an estimate beyond the host capacity is replaced by the trusted estimate when that fits. usage: 🐍️.py <corpus.json> prints the expected results as JSON."""
import json, math, statistics, sys

MIB = 1048576
with open(sys.argv[1], encoding="utf-8") as handle:
    corpus = json.load(handle)

def pressured(case):
    gap = case["peakChargedBytes"] - case["peakRssBytes"]
    return case["swapped"] or (gap >= 256 * MIB and case["peakChargedBytes"] > 2 * case["peakRssBytes"])

def forecast(rows):
    peaks = [rss * MIB for rss, _charged, flagged in rows if not flagged][-8:]
    if not peaks:
        return None
    newest = peaks[-1]
    kept = [peak for index, peak in enumerate(peaks) if index == len(peaks) - 1 or peak <= newest * 1.5]
    p95 = kept[0] if len(kept) == 1 else statistics.quantiles(kept, n=100, method="inclusive")[94]
    return max(math.ceil(1.15 * p95), 256 * MIB)

def progress(case):
    predicted, trusted, capacity = case["predictedMiB"] * MIB, case["trustedMiB"], case["capacityMiB"] * MIB
    if trusted is not None and predicted > capacity and trusted * MIB <= capacity:
        return trusted * MIB
    return predicted

print(json.dumps({
    "pressure": [pressured(case) for case in corpus["pressure"]],
    "forecast": [forecast(case["rows"]) for case in corpus["forecast"]],
    "forwardProgress": [progress(case) for case in corpus["forwardProgress"]],
}))
