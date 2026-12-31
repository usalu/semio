#!/usr/bin/env python3
"""🛡️ Runs one command of ours on the hub under the main session's rules: not begun below 28 GiB free, inside a quiet time or later than its last start; ended when the sync's small file is older than 10 s twice, the sync is a new process, less than 25 GiB are free or the quiet time begins. Usage: watched-compile.py <last start HH:MM> <quiet from HH:MM> <quiet to HH:MM> -- <command>…"""
import json, os, shutil, signal, subprocess, sys, time
L = "/Users/ueli/Documents/semio"; last, quiet, until = sys.argv[1:4]; command = sys.argv[sys.argv.index("--") + 1:]; say = lambda *a: print(time.strftime("%T"), *a, flush=True)
minute = lambda text: (int(text[:2]) * 60 + int(text[3:]) + 720) % 1440
free = lambda: shutil.disk_usage(L).free / 2**30
def beat():
    try: d = json.load(open(L + "/.cache/f/boot/beat.json")); return d["pid"], time.time() - d["wallMs"] / 1000
    except (OSError, ValueError): return 0, 99.0
now = minute(time.strftime("%H:%M")); say("free", round(free(), 1), "GiB")
if free() < 28: say("NOT BEGUN: less than 28 GiB free"); sys.exit(75)
if minute(last) < now < minute(until): say("NOT BEGUN: too close to the quiet time"); sys.exit(75)
first = beat()[0]; bad = 0; worst = 0.0; least = 999.0; run = subprocess.Popen(command, cwd=L, start_new_session=True)
while run.poll() is None:
    time.sleep(2); pid, age = beat(); f = free(); worst, least = max(worst, age), min(least, f); bad = bad + 1 if pid != first or age > 10 else 0; now = minute(time.strftime("%H:%M"))
    why = f"sync {pid}, beat {age:.0f} s old" if bad >= 2 else f"{f:.1f} GiB free" if f < 25 else "the quiet time begins" if minute(quiet) <= now < minute(until) else None
    if why: say("ENDED BY THE WATCH:", why); os.killpg(run.pid, signal.SIGTERM); run.wait(); say("oldest beat", round(worst, 1), "s, least free", round(least, 1)); sys.exit(76)
say("exit", run.returncode, "oldest beat", round(worst, 1), "s, least free", round(least, 1), "GiB"); sys.exit(run.returncode)
