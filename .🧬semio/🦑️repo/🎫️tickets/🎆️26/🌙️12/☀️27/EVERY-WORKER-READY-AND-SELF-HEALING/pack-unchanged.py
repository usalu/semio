#!/usr/bin/env python3
"""🔏️ Reads a git pack and its index once and compares the SHA-1 of each with its own last 20 bytes, and the index's name for the pack with the pack's; unpacks nothing, changes nothing. Exit 0 all equal, 1 a difference, 3 ended by the watch, 2 usage. Watch as for the full check: beat of the sync older than 10 s twice, a new sync process, less than 25 GiB free, or three of six workers publishing more than half longer than in `verify-pack-before.json`.
Usage: nice -n 19 python3 -I pack-unchanged.py <pack without extension> [MB per second, default 50] [no-watch]"""
import hashlib, importlib.util, json, os, shutil, statistics, sys, time
if len(sys.argv) < 2: sys.exit(__doc__)
stem, pace, watched = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 50.0, "no-watch" not in sys.argv
S = "/Users/Shared/semio-store/v1/origins/"; SIX = ["g1-m03", "g1-m07", "g1-m10", "g1-m15", "g1-m18", "g1-m21"]; H = os.path.dirname(os.path.abspath(__file__)); L = "/Users/ueli/Documents/semio"
say = lambda *a: print(time.strftime("%T"), *a, flush=True)
def beat():
    try: d = json.load(open(L + "/.cache/f/boot/beat.json")); return d["pid"], time.time() - d["wallMs"] / 1000
    except (OSError, ValueError): return 0, 99.0
before = json.load(open(H + "/🗑️generated/verify-pack-before.json")) if watched else {}; first = beat()[0]; began = time.time(); state = {"bad": 0, "at": 0.0, "worst": 0.0, "least": 999.0}; seen, found = {}, {}
def watch():
    if not watched or time.time() - state["at"] < 2: return
    state["at"] = time.time(); pid, age = beat(); free = shutil.disk_usage(L).free / 2**30; state["worst"] = max(state["worst"], age); state["least"] = min(state["least"], free); state["bad"] = state["bad"] + 1 if pid != first or age > 10 else 0
    for m in SIX:
        try: a = json.load(open(S + m + "/activity.json"))
        except (OSError, ValueError): continue
        t = a["turnMs"] / 1000
        if m in seen and seen[m] != t and time.time() - t > began: found.setdefault(m, []).append(a["stages"].get("publish", 0) / 1000)
        seen[m] = t
    longer = [m for m, v in found.items() if len(v) >= 3 and len(before.get(m, [])) >= 3 and statistics.median(v) > 1.5 * max(statistics.median(before[m]), 5)]
    why = f"sync {pid}, beat {age:.0f} s old" if state["bad"] >= 2 else f"{free:.1f} GiB free" if free < 25 else f"publishing longer on {longer}" if len(longer) >= 3 else None
    if why: say("ended by the watch:", why); sys.exit(3)
def own(path):
    size = os.path.getsize(path); left = size - 20; digest = hashlib.sha1(); start = time.time(); done = 0
    with open(path, "rb", buffering=0) as file:
        while left:
            block = file.read(min(4 << 20, left))
            if not block: say("shorter than expected:", path[-60:]); sys.exit(1)
            digest.update(block); left -= len(block); done += len(block); watch(); time.sleep(max(0, done / (pace * 1e6) - (time.time() - start)))
        tail = file.read(); file.seek(size - 40); named = file.read(20).hex()
    say(os.path.basename(path), size, "bytes, computed", digest.hexdigest(), "own last 20 bytes", tail.hex(), "EQUAL" if digest.digest() == tail else "DIFFERENT"); return digest.digest() == tail, tail.hex(), named
index, _, named = own(stem + ".idx"); pack, tail, _ = own(stem + ".pack"); joined = named == tail
say("index names this pack:", joined, "| seconds", round(time.time() - began), "| oldest beat", round(state["worst"], 1), "s | least free", round(state["least"], 1), "GiB"); sys.exit(0 if index and pack and joined else 1)
