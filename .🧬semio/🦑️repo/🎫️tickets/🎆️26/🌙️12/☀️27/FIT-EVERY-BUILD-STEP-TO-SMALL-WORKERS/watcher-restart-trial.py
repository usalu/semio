"""🧪️ The trial of 29 December, allowed by the main session: ends `semio-repo-watch` once with TERM at 06:55:30 and measures fseventsd and the watcher every 10 s from 06:50:30 to 07:10:30. Does nothing else; without exactly one watcher below the journal host it does not end anything. usage: watcher-restart-trial.py <out.tsv>"""
import collections, datetime, os, signal, subprocess, sys, time
def seconds(text):
    total = 0.0
    for part in text.rpartition("-")[2].split(":"): total = total * 60 + float(part)
    return total + int(text.rpartition("-")[0] or 0) * 86400
def table(): return [l.split(None, 4) for l in subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,time=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines()]
def watchers(rows):
    hosts = {r[0] for r in rows if len(r) == 5 and "--host" in r[4] and r[4].rstrip().endswith("/journal-host")}
    return [r for r in rows if len(r) == 5 and r[4].endswith("/semio-repo-watch serve") and r[1] in hosts]
if datetime.date.today() != datetime.date(2026, 12, 29): sys.exit("closed: this trial ended a service of the hub at a set time of one day (RULE since 13:50, coordination-2026-12-31.md)")
day = datetime.date.today(); at = lambda h, m, s: datetime.datetime(day.year, day.month, day.day, h, m, s).timestamp()
begin, cut, end = at(6, 50, 30), at(6, 55, 30), at(7, 10, 30); out = open(sys.argv[1], "w", buffering=1); print("at\tfseventsd cores\tMB\twatcher pid\tMB\tnote", file=out)
time.sleep(max(0, begin - time.time())); before = {}; old = None; done = False; ended = None; missing = None
while time.time() < end:
    now = time.time(); rows = table(); daemon = next(r for r in rows if len(r) == 5 and r[4].endswith("/fseventsd")); used = seconds(daemon[3]); mine = watchers(rows); note = ""
    if not done and now >= cut:
        done = True
        if len(mine) == 1: ended = mine[0][0]; os.kill(int(ended), signal.SIGTERM); missing = now; note = f"TERM sent to {ended}"
        else: note = f"not ended: {len(mine)} watchers"
    elif missing and any(r[0] != ended for r in mine): note = f"back after at most {now - missing:.0f} s"; missing = None
    elif missing and now - missing > 120: note = "NOT BACK AFTER TWO MINUTES"; print(note, flush=True); missing = None
    group = collections.Counter()
    for r in rows:
        if len(r) == 5 and r[0] in before: group["bun" if "/bun" in r[4][:140] else "python" if "ython" in r[4][:140] else "git" if "/git" in r[4][:80] else "nfsd" if "nfsd" in r[4][:40] else "spotlight" if "/md" in r[4] and "Metadata" in r[4] else "sync" if "replica run" in r[4] else "rust" if "rustc" in r[4][:120] else "other"] += max(0, seconds(r[3]) - before[r[0]]) / max(1, now - old[0]) if old else 0
    before = {r[0]: seconds(r[3]) for r in rows if len(r) == 5}; note = (note + " | " if note else "") + " ".join(f"{k} {v:.1f}" for k, v in group.most_common(5) if v > .05)
    print(time.strftime("%H:%M:%S"), f"{(used - old[1]) / (now - old[0]):.2f}" if old else "-", int(daemon[2]) // 1024, ",".join(r[0] for r in mine) or "none", ",".join(str(int(r[2]) // 1024) for r in mine) or "-", note, sep="\t", file=out); old = (now, used); time.sleep(max(0, 10 - (time.time() - now)))
print("complete")
