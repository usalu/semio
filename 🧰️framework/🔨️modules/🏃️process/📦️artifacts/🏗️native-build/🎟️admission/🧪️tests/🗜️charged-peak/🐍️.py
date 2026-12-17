"""🗜️ Independent Python oracle of the recorded unit peak (standard library only), written from the prose: a compiler reports its peak resident bytes when it ends and a charged-bytes sample every second while it runs; the watchdog judges the unit by the largest number among the resident peak and every charged sample; the ledger records the resident peak and the largest charged sample apart and marks the unit pressured when the charged peak exceeds twice the resident peak by at least 256 MiB. usage: 🐍️.py <corpus.json> prints the watchdog peak, the recorded resident peak, the recorded charged peak and the pressured mark of every case as JSON."""
import json, sys

with open(sys.argv[1], encoding="utf-8") as handle:
    corpus = json.load(handle)
def row(case):
    charged = max(case["chargedSamples"], default=0)
    return {"watchdog": max(case["peakRssBytes"], charged), "peakRssBytes": case["peakRssBytes"], "peakChargedBytes": charged, "pressured": charged - case["peakRssBytes"] >= 256 * 1048576 and charged > 2 * case["peakRssBytes"]}

print(json.dumps([row(case) for case in corpus["cases"]]))
