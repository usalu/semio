"""🧮 Independently checks the ticket's failed-attempt risk cases."""
import json
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    corpus = json.load(source)

rows = []
for case in corpus["cases"]:
    values = []
    for sample in case["samples"]:
        signal = (sample["signal"], sample["status"]) in (("SIGTERM", 143), ("SIGKILL", 137))
        if sample["crate"] == corpus["crate"] and sample["profile"] == corpus["profile"] and sample["started"] is True and sample["cause"] == "unknown" and signal and type(sample["peakBytes"]) is int and 0 < sample["peakBytes"] <= 9007199254740991 and type(sample["threads"]) is int and 0 <= sample["threads"] <= 64:
            values.append((sample["peakBytes"] + 1048575) // 1048576)
    risk = max(values, default=None)
    row = {"name": case["name"], "risk": risk, "threads": 1 if risk is not None and risk > corpus["budgetMegabytes"] else None}
    assert row == {"name": case["name"], "risk": case["risk"], "threads": case["threads"]}
    rows.append(row)
print(json.dumps(rows, separators=(",", ":")))
