"""🎞️ Replays the admission of one test file on the recorded memory samples of five workers: both gates a lent job passes (the need gate: available minus floor covers the booking; the ledger gate: available minus floor, light lane, pressure charge and the reserved-but-unobserved memory of the grants covers it, and the managed budget) under each way of booking.

Usage: python3 -I offload-saturation-testfile-replay.py <samples.jsonl>"""
import json
import sys

FLOOR_SHARE, LANE, RESERVE = 0.20, 1024, 4096
rows = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
rows = [row for row in rows if row.get("grants") and row.get("memory") and row.get("host")]


def fits(row, need, lane, charged):
    host, grants = row["host"]["memory"], row["grants"]["top"]
    total, available = host["totalMegabytes"], host["availableMegabytes"]
    floor = max(1536, min(4096, int(total * FLOOR_SHARE)))
    charge = 0
    if charged or host["pressure"] != "normal":
        credited = int(host["compressedMegabytes"] * 0.5) if host["pressure"] == "normal" else 0
        swapped = int(max(0, host["swapUsedMegabytes"] - int(total * 0.25)) * 0.5)
        charge = max(0, min(available, credited + swapped, int(total * 0.075)))
    committed = sum(grant["bookedMegabytes"] for grant in grants)
    observed = sum(grant["observedMegabytes"] or 0 for grant in grants)
    unrealized = sum(max(0, grant["bookedMegabytes"] - (grant["observedMegabytes"] or 0)) for grant in grants)
    managed = observed + sum(grant["bookedMegabytes"] for grant in grants if grant["observedMegabytes"] is None)
    unmanaged = max(total - (available - charge) - managed, RESERVE)
    ledger = min(available - charge - lane - floor - unrealized, total - floor - unmanaged - committed)
    return available - floor >= need, ledger >= need


origins = sorted({row["origin"] for row in rows})
cases = [
    ("a today: 1536, lane kept", 1536, LANE, True),
    ("a today: 1536, lane lent", 1536, 0, True),
    ("b learned 667 (class peak 580 x 1.15), lane kept", 667, LANE, True),
    ("b learned 667, lane lent", 667, 0, True),
    ("b learned 1364 (largest seen 1186 x 1.15), lane lent", 1364, 0, True),
    ("b learned 512 (floor of the rule), lane kept", 512, LANE, True),
    ("c 1536, no charge while normal, lane kept", 1536, LANE, False),
    ("c 1536, no charge while normal, lane lent", 1536, 0, False),
    ("b+c 667, no charge while normal, lane lent", 667, 0, False),
]
print("samples", {origin: sum(row["origin"] == origin for row in rows) for origin in origins})
print(f"{'booking':56}" + "".join(f"{origin:>14}" for origin in origins) + "  all (both gates) | need gate alone")
for name, need, lane, charged in cases:
    both, gate, cells = 0, 0, []
    for origin in origins:
        results = [fits(row, need, lane, charged) for row in rows if row["origin"] == origin]
        here = sum(first and second for first, second in results)
        both, gate = both + here, gate + sum(first for first, _ in results)
        cells.append(f"{here:>14}")
    print(f"{name:56}" + "".join(cells) + f"  {100 * both / len(rows):5.1f} % | {100 * gate / len(rows):5.1f} %")
pressures = {value: sum(row["host"]["memory"]["pressure"] == value for row in rows) for value in ("normal", "warn", "critical")}
print("pressure", pressures)

if len(sys.argv) > 2:
    peaks = json.load(open(sys.argv[2], encoding="utf-8"))
    print(f"\nper-file learned peak x 1.15 (at least 512), averaged over {len(peaks)} measured files")
    for name, lane, charged in (("b lane kept", LANE, True), ("b lane lent", 0, True), ("b+c lane lent", 0, False)):
        cells = []
        for origin in origins + [None]:
            own = [row for row in rows if origin is None or row["origin"] == origin]
            hits = sum(all(fits(row, max(512, -(-peak * 11500 // 10000)), lane, charged)) for row in own for peak in peaks)
            cells.append(f"{100 * hits / (len(own) * len(peaks)):>13.1f}%")
        print(f"{name:56}" + "".join(cells))
