"""🧯️ Replays the pressure charge that applies only under measured pressure (OS level above normal, or the swap counter risen within a quiet window) against the recorded memory samples: how many test-file admissions it adds with the light lane kept and lent, and for every added one the lowest memory the machine reached in the following minutes minus the job's observed peak, against the floor.

Usage: python3 -I offload-saturation-pressure-charge-replay.py <samples.jsonl> <peaks.json>"""
import json
import sys

LANE = 1024
rows = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
rows = [row for row in rows if row.get("grants") and row.get("memory") and row.get("host")]
peaks = json.load(open(sys.argv[2], encoding="utf-8"))
origins = sorted({row["origin"] for row in rows})


def parts(row):
    host, grants = row["host"]["memory"], row["grants"]["top"]
    total, compressed = host["totalMegabytes"], host["compressedMegabytes"]
    floor = max(1536, min(4096, int(total * 0.20)))
    credit = int(compressed * 0.5) if host["pressure"] == "normal" else 0
    swapped = int(max(0, host["swapUsedMegabytes"] - int(total * 0.25)) * 0.5)
    return host, grants, total, floor, credit, swapped


def admits(row, need, lane, charge_of):
    host, grants, total, floor, credit, swapped = parts(row)
    available = host["availableMegabytes"]
    charge = max(0, min(available, charge_of(credit, swapped), int(total * 0.075)))
    committed = sum(g["bookedMegabytes"] for g in grants)
    observed = sum(g["observedMegabytes"] or 0 for g in grants)
    unrealized = sum(max(0, g["bookedMegabytes"] - (g["observedMegabytes"] or 0)) for g in grants)
    managed = observed + sum(g["bookedMegabytes"] for g in grants if g["observedMegabytes"] is None)
    unmanaged = max(total - (available - charge) - managed, 4096)
    ledger = min(available - charge - lane - floor - unrealized, total - floor - unmanaged - committed)
    return available - floor >= need and ledger >= need


def full(credit, swapped):
    return credit + swapped


def quiet(series, at, window):
    now = series[at]["atMs"]
    if now - series[0]["atMs"] < window:
        return False
    return all(r["host"]["memory"]["pressure"] == "normal" and r["memory"]["host"]["swapOutMegabytesPerSecond"] == 0 and r["memory"]["host"]["pressure"] == "normal" for r in series[: at + 1] if now - r["atMs"] <= window)


for window in (60_000, 180_000, 300_000):
    for label, calm in (("no charge when calm", lambda c, s: 0), ("only the swap part dropped when calm", lambda c, s: c)):
        for lane_label, lane in (("lane kept", LANE), ("lane lent", 0)):
            old_below = total_before = total_after = added = quiet_samples = below = below_truly = pressure_after = 0
            worst = worst_truly = None
            for origin in origins:
                series = sorted((r for r in rows if r["origin"] == origin), key=lambda r: r["atMs"])
                for at, row in enumerate(series):
                    calm_here = quiet(series, at, window)
                    quiet_samples += calm_here
                    ahead = [r for r in series[at:] if r["atMs"] - row["atMs"] <= 180_000]
                    ungrown = sum(max(0, g["bookedMegabytes"] - (g["observedMegabytes"] or 0)) for g in row["grants"]["top"])
                    floor = parts(row)[3]
                    for peak in peaks:
                        need = max(512, -(-peak * 11500 // 10000))
                        before = admits(row, need, lane, full)
                        after = before or (calm_here and admits(row, need, lane, calm))
                        total_before += before
                        total_after += after
                        if before:
                            old_below += min(r["host"]["memory"]["availableMegabytes"] for r in ahead) - ungrown - peak - floor < 0
                        if not after or before:
                            continue
                        added += 1
                        left = min(r["host"]["memory"]["availableMegabytes"] for r in ahead) - ungrown - peak - floor
                        truly = min(r["host"]["memory"]["availableMegabytes"] - parts(r)[4] for r in ahead) - ungrown - peak - floor
                        below += left < 0
                        below_truly += truly < 0
                        pressure_after += any(r["host"]["memory"]["pressure"] != "normal" for r in ahead)
                        worst = left if worst is None else min(worst, left)
                        worst_truly = truly if worst_truly is None else min(worst_truly, truly)
            cells = len(rows) * len(peaks)
            print(f"window {window // 1000:>3}s | {label:38} | {lane_label} | quiet samples {quiet_samples:>3}/{len(rows)} | {100 * total_before / cells:5.1f} % -> {100 * total_after / cells:5.1f} % | today already below floor {old_below} of {total_before} | added {added} | below floor {below} (without compressor credit {below_truly}) | worst margin {worst} / {worst_truly} MB | pressure within 3 min {pressure_after}")
