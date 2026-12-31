#!/usr/bin/env python3
"""🔎️ Reads the hub's new git pack through with git, started by the main session's word with `now`: two threads, nice 19 alone, booked; changes nothing. Ends itself when the sync's small file is older than 10 s, the sync is a new process, less than 32 GiB are free, or at least three of six workers publish more than half longer than before (median of at least three turns each, against `verify-pack-before.json`)."""
import json, os, shutil, signal, statistics, subprocess, sys, time
L = "/Users/ueli/Documents/semio"; H = os.path.dirname(os.path.abspath(__file__)); S = "/Users/Shared/semio-store/v1/origins/"; SIX = ["g1-m03", "g1-m07", "g1-m10", "g1-m15", "g1-m18", "g1-m21"]; KEEP = H + "/🗑️generated/verify-pack-before.json"
say = lambda *a: print(time.strftime("%T"), *a, flush=True)
def turns(seen, found, since):
    for m in SIX:
        try: a = json.load(open(S + m + "/activity.json"))
        except (OSError, ValueError): continue
        t = a["turnMs"] / 1000
        if m in seen and seen[m] != t and time.time() - t > since: found.setdefault(m, []).append(a["stages"].get("publish", 0) / 1000)
        seen[m] = t
def beat():
    try: d = json.load(open(L + "/.cache/f/boot/beat.json")); return d["pid"], time.time() - d["wallMs"] / 1000
    except (OSError, ValueError): return 0, 99.0
def record(until):
    seen, found, since = {}, {}, time.time()
    while time.strftime("%H:%M") < until: turns(seen, found, since); time.sleep(4)
    os.makedirs(os.path.dirname(KEEP), exist_ok=True); json.dump(found, open(KEEP, "w")); say("before:", {m[3:]: (len(v), round(statistics.median(v))) for m, v in found.items()})
def verify():
    before = json.load(open(KEEP)); pid, _ = beat(); began = time.time(); worst = 0.0; least = 999; bad = 0; seen, found = {}, {}; last = 0
    run = subprocess.Popen(["repo", "capacity", "run", "--memory=4096", "--", "/usr/bin/time", "-l", "nice", "-n", "19", "git", "--no-optional-locks", "-c", "pack.threads=2", "-c", "core.fsmonitor=false", "verify-pack", ".git/objects/pack/pack-917a03c90c16a06938948ecf7364a2ce3fab13ad.idx"], cwd=L, env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}, start_new_session=True)
    say("started, sync", pid); why = None
    while run.poll() is None:
        time.sleep(2); now, age = beat(); worst = max(worst, age); free = shutil.disk_usage(L).free / 2**30; least = min(least, free); turns(seen, found, began)
        bad = bad + 1 if now != pid or age > 10 else 0
        longer = [m for m, v in found.items() if len(v) >= 3 and len(before.get(m, [])) >= 3 and statistics.median(v) > 1.5 * max(statistics.median(before[m]), 5)]
        if bad >= 2: why = f"sync {now}, beat {age:.0f} s old"
        elif free < 32: why = f"{free:.1f} GiB free"
        elif len(longer) >= 3: why = f"publishing longer on {longer}"
        if why: say("ended by the watch:", why); os.killpg(run.pid, signal.SIGTERM); run.wait(); break
        if time.time() - last > 600: last = time.time(); say("runs", round((last - began) / 60), "min; oldest beat", round(worst, 1), "s; least free", round(least, 1), "GiB; publish medians", {m[3:]: (len(v), round(statistics.median(v))) for m, v in found.items()})
    say("verify-pack exit", run.returncode, "after", round((time.time() - began) / 60, 1), "min; oldest beat", round(worst, 1), "s; least free", round(least, 1), "GiB"); return 3 if why else run.returncode
if sys.argv[1:2] == ["now"]: sys.exit(verify())
if sys.argv[1:2] == ["record"]: record(sys.argv[2]); sys.exit(0)
if sys.argv[1:2] == ["record-then-now"]: record(sys.argv[2]); sys.exit(verify())
sys.exit("only on the word of the main session: now | record-then-now HH:MM")
