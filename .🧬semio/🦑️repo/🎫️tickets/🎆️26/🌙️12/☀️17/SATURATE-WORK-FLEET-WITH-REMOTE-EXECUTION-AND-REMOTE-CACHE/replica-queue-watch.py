#!/usr/bin/env python3
"""Prints one table of the replica queues of all origins from the attestations in the fleet store (queue.incoming / queue.checkout, blobs wanted, attestation age, daemon digest, sync, apply latency p50, failure classes). `--loop <seconds>` repeats; `--csv <file>` appends rows (origin, wall ms, incoming, checkout) so the net rate of a queue can be read from two samples."""
import glob, json, os, sys, time
ROOT = "/Users/Shared/semio-store/v1/origins"
def rows():
    now = time.time()
    for f in sorted(glob.glob(os.path.join(ROOT, "g1-*", "attest.json"))):
        origin = f.split(os.sep)[-2]
        try: d = json.load(open(f))
        except Exception: continue
        q = d.get("queue") or {}
        lat = ((d.get("latency") or {}).get("applyMs") or {}).get("p50")
        fails = ",".join(f"{x['kind']}x{x['count']}" for x in (d.get("failures") or []))
        yield dict(origin=origin, age=int(now - os.path.getmtime(f)), incoming=q.get("incoming"), checkout=q.get("checkout"), blobs=len(q.get("blobs") or []), sync=d.get("sync"), code=str(d.get("daemonDigest") or d.get("code"))[:8], p50=lat, fails=fails, wall=d.get("wallMs"))
def show(csv):
    print(time.strftime("%H:%M:%S"), "origin   age(s)  incoming checkout blobs sync code     applyP50(s) failures")
    total = 0
    for r in rows():
        total += (r["checkout"] or 0) if r["age"] < 600 else 0
        print(f"{r['origin']:<8} {r['age']:>7} {str(r['incoming']):>8} {str(r['checkout']):>8} {r['blobs']:>5} {str(r['sync']):<5} {r['code']} {'' if r['p50'] is None else round(r['p50']/1000):>10} {r['fails']}")
        if csv: open(csv, "a").write(f"{r['origin']},{r['wall']},{r['incoming']},{r['checkout']}\n")
    print("sum of checkout queues of live origins:", total)
args = sys.argv[1:]
csv = args[args.index("--csv") + 1] if "--csv" in args else None
if "--loop" in args:
    gap = int(args[args.index("--loop") + 1])
    while True:
        show(csv); time.sleep(gap)
else:
    show(csv)
