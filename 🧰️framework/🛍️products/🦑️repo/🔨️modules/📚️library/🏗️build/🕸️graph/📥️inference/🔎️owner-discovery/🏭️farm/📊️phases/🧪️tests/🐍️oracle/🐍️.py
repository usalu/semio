import json, sys

out = []
for case in json.load(sys.stdin):
    spans, current = [], None
    def close(at, rss):
        global current
        if current is not None:
            spans.append((current["phase"], at - current["start"], max(current["peak"], rss)))
            current = None
    for s in case["steps"]:
        if s["op"] == "mark":
            close(s["at"], s["rss"]); current = {"phase": s["phase"], "start": s["at"], "peak": s["rss"]}
        elif s["op"] == "sample" and current is not None:
            current["peak"] = max(current["peak"], s["rss"])
        elif s["op"] == "finish":
            close(s["at"], s["rss"])
    merged = {}
    for phase, ms, peak in spans:
        m = merged.setdefault(phase, [0, 0]); m[0] += ms; m[1] = max(m[1], peak)
    out.append({"name": case["name"], "phases": [{"phase": p, "milliseconds": v[0], "peakMegabytes": int(v[1] / 1048576 + 0.5)} for p, v in merged.items()]})
json.dump(out, sys.stdout)
