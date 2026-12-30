"""🌊️ Catches who takes the space while it falls: every minute the free space, the volumes and the heavy commands; when it fell by 1.5 GiB within ten minutes, also every open file above 80 MB (deleted ones marked) and what grew among them. Reads only. usage: disk-wave.py <out.jsonl> <HHMM until>"""
import collections, json, re, subprocess, sys, time
out, until = sys.argv[1:]; run = lambda *c, t=50: subprocess.run(c, capture_output=True, text=True, errors="replace", timeout=t).stdout
past = collections.deque(maxlen=10); known = {}; last = 0
def opened():
    rows = {}
    for line in run("lsof", "-nP", "-w", "-b", "+c", "0", "-s", t=240).splitlines()[1:]:
        f = line.split(None, 8)
        if len(f) == 9 and f[4] == "REG" and f[6].isdigit() and int(f[6]) > 80 << 20: rows[f[5] + ":" + f[7]] = (int(f[6]), f[0], f[1], f[8][-150:])
    return rows
def volumes(): return {f[8]: round(int(f[2]) / 2**20, 2) for f in (l.split(None, 8) for l in run("df", "-Pk").splitlines()[1:]) if len(f) >= 6 and f[0].startswith("/dev/") for f in [f + [""] * 9] for f in [f[:8] + [f[5]]]}
def heavy(): return sorted({m[0][-110:] for line in run("ps", "-axo", "etime=,command=").splitlines() for m in [re.findall(r"repo (?:stage|typecheck|test|cargo|run|tools|land)[^\n]*", line)] if m and "zsh -c" not in line and "hub-slot" not in line})[:12]
while time.strftime("%H%M") < until:
    try:
        s = volumes(); free = int(run("df", "-Pk", "/System/Volumes/Data").splitlines()[-1].split()[3]) / 2**20; row = {"at": time.strftime("%H:%M:%S"), "free": round(free, 2), "volumes": s, "heavy": heavy()}; past.append(free)
        if max(past) - free > 1.5 and time.time() - last > 170:
            last = time.time(); now = opened(); row["open"] = sorted(([round(v[0] / 2**30, 2), round((v[0] - known.get(k, (0,))[0]) / 2**30, 2), *v[1:]] for k, v in now.items()), reverse=True)[:25]; known = now
        open(out, "a").write(json.dumps(row, ensure_ascii=False) + "\n")
    except (subprocess.TimeoutExpired, OSError, ValueError, IndexError) as error: open(out, "a").write(json.dumps({"at": time.strftime("%H:%M:%S"), "error": str(error)[:200]}) + "\n")
    time.sleep(60)
