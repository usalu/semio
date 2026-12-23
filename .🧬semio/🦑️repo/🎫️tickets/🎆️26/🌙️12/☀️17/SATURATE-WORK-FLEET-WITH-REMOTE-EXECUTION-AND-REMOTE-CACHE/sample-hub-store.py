"""📊️ Records hub free space, raw and compressed stored objects and the lowest serving worker every 10 minutes until 20:00; prints one line when a limit is crossed."""
import json, os, shutil, subprocess, sys, time

TICKET = os.path.dirname(os.path.abspath(__file__))
WORKSPACE = TICKET.split("/.🧬semio/")[0]
REPORT = os.path.join(TICKET, "hub-store-samples-2026-12-23.md")
OBJECTS = os.path.expanduser("~/.cache/semio/cas/v1/o")
END = time.mktime(time.strptime("2026-12-23 20:00", "%Y-%m-%d %H:%M"))


def stored():
    totals = {False: [0, 0], True: [0, 0]}
    for prefix in os.scandir(OBJECTS):
        for entry in os.scandir(prefix.path):
            try:
                size = entry.stat().st_blocks * 512
            except OSError:
                continue
            row = totals[entry.name.endswith(".z")]
            row[0] += 1
            row[1] += size
    return totals[False], totals[True]


def lowest():
    try:
        out = subprocess.run(["repo", "fleet", "status", "--json"], cwd=WORKSPACE, capture_output=True, text=True, timeout=500).stdout
        rows = json.loads(out)["workers"]["rows"]
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired):
        return None
    live = [(r["diskFreeBytes"] / 1e9, r["origin"]) for r in rows if r.get("diskFreeBytes") is not None and (r.get("recordAgeSeconds") or 1e9) < 900 and r["origin"] != "g1-server"]
    return min(live) if live else None


def main():
    if not os.path.exists(REPORT):
        with open(REPORT, "w") as report:
            report.write("# 📊️ Hub and content store, every 10 minutes (2026-12-23)\n\nStored bytes are allocated blocks of `~/.cache/semio/cas/v1/o`; packed objects are the `.z` files. GB = 1e9 bytes.\n\n| time | hub free GiB | raw objects | raw GB | packed objects | packed GB | lowest serving worker (GB) |\n|---|---|---|---|---|---|---|\n")
    crossed = set()
    while True:
        began = time.time()
        raw, packed = stored()
        free = shutil.disk_usage("/System/Volumes/Data").free / 2**30
        worker = lowest()
        with open(REPORT, "a") as report:
            report.write(f"| {time.strftime('%H:%M')} | {free:.1f} | {raw[0]} | {raw[1] / 1e9:.2f} | {packed[0]} | {packed[1] / 1e9:.2f} | {f'{worker[1]} {worker[0]:.1f}' if worker else 'not readable'} |\n")
        now = set()
        if free < 32:
            now.add("hub")
        if worker and worker[0] < 9:
            now.add(worker[1])
        if now - crossed:
            print(f"CROSSED {sorted(now)} hub {free:.1f} GiB lowest {worker}", flush=True)
        crossed = now
        if began >= END:
            print("sampling finished", flush=True)
            return
        time.sleep(max(0, min(began + 600, END) - time.time()))


sys.exit(main())
