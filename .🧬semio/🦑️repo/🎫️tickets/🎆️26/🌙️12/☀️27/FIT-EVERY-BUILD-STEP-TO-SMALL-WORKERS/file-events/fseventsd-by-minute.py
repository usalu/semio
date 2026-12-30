"""🕰️ fseventsd once a minute: cores used, resident memory, and from its own log the losses and new streams of each client. Reads only. usage: fseventsd-by-minute.py <minutes> <out.tsv>"""
import collections, re, subprocess, sys, time
def seconds(text):
    total = 0.0
    for part in text.rpartition("-")[2].split(":"): total = total * 60 + float(part)
    return total + int(text.rpartition("-")[0] or 0) * 86400
def daemon():
    for line in subprocess.run(["ps", "-axo", "pid=,rss=,time=,comm="], capture_output=True, text=True).stdout.splitlines():
        f = line.split(None, 3)
        if f[3].endswith("/fseventsd"): return int(f[0]), int(f[1]) / 1024, seconds(f[2])
pid, memory, used = daemon(); at = time.time(); open(sys.argv[2], "a").write("at\tcores\tresident MB\tlosses\tnew streams\tclients that lost\n")
for _ in range(int(sys.argv[1])):
    time.sleep(max(0, at + 60 - time.time())); began = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(at)); now = time.time(); _, memory, total = daemon(); lost = collections.Counter(); fresh = 0
    try:
        for line in subprocess.run(["log", "show", "--start", began, "--style", "compact", "--predicate", 'process == "fseventsd" AND subsystem == "com.apple.fsevents"'], capture_output=True, text=True, errors="replace", timeout=50).stdout.splitlines():
            m = re.search(r"DROPPED event to pid (\d+)", line)
            if m: lost[m[1]] += 1
            elif "fsevent_add_client" in line: fresh += 1
        words = f"{sum(lost.values())}\t{fresh}\t{dict(lost)}"
    except subprocess.TimeoutExpired: words = "-\t-\tlog too slow"
    open(sys.argv[2], "a").write(f"{time.strftime('%H:%M:%S', time.localtime(now))}\t{(total - used) / (now - at):.2f}\t{memory:.0f}\t{words}\n"); used, at = total, now
