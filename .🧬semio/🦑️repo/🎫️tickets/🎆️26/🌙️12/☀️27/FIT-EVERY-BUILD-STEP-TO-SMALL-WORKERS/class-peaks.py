"""📏️ Measured peak and duration of every operation class the capacity gate learned (its last samples per class); reads estimates.json only. usage: class-peaks.py <days> [minimum MB]"""
import json, os, statistics as s, sys, time
days, least = float(sys.argv[1]), float(sys.argv[2]) if len(sys.argv) > 2 else 1024
now = time.time() * 1000; rows = []
for name, value in json.load(open(os.path.expanduser("~/Library/Caches/semio/host-capacity/estimates.json")))["classes"].items():
    samples = [x for x in value["samples"] if x["atMs"] > now - days * 86400e3 and "peakMegabytes" in x and "activeMilliseconds" in x]
    if not samples: continue
    peaks = sorted(x["peakMegabytes"] for x in samples); seconds = [x["activeMilliseconds"] / 1000 for x in samples]
    span = max((max(x["atMs"] for x in samples) - min(x["atMs"] for x in samples)) / 86400e3, 1)
    rows.append((peaks[-1], s.median(peaks), s.median(seconds), max(seconds), len(samples), len(samples) / span, name))
print(f"{len(rows)} classes with samples; max MB | median MB | median s | max s | samples | about per day | class")
for r in sorted(rows, key=lambda r: -r[1] * r[2] * r[5]):
    if r[0] >= least: print(" | ".join(f"{x:.0f}" for x in r[:5]) + f" | {r[5]:.1f} | {r[6][:120]}")
