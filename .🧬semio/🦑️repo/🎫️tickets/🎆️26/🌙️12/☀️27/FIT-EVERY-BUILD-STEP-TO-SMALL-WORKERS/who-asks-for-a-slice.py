"""🙋️ Once a minute: is a slice worker running on this machine, and below which commands? Writes a row when one appears and when it ends. Reads only. Usage: who-asks-for-a-slice.py HH:MM <out>"""
import re, subprocess, sys, time
known = {}
def short(c): return (re.search(r"(--semio-role=\S+.*|repo (?:\S+ ?){1,8}|show projects.*|service host.*)$", c[-260:]) or re.search(r"(.{0,110})$", c)).group(1)[:200]
while time.strftime("%H:%M") < sys.argv[1]:
    ps = {}
    for l in subprocess.run(["ps", "-Awwo", "pid=,ppid=,rss=,etime=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        p = l.split(None, 4)
        if len(p) == 5: ps[int(p[0])] = p
    now = {p for p, v in ps.items() if "slice-worker" in v[4] and "who-asks" not in v[4]}
    with open(sys.argv[2], "a") as out:
        for p in now:
            if p not in known:
                chain, q = [], p
                while q in ps and q > 1 and len(chain) < 9: chain.append(f"{q} {ps[q][3]} {short(ps[q][4])}"); q = int(ps[q][1])
                known[p] = time.time(); print(time.strftime("%H:%M:%S"), "BEGINS", *chain, sep="\n   ", file=out)
            if int(ps[p][2]) > 1048576: print(time.strftime("%H:%M:%S"), p, int(ps[p][2]) // 1024, "MB", file=out)
        for p in list(known):
            if p not in now: print(time.strftime("%H:%M:%S"), "ENDS", p, f"after {time.time()-known.pop(p):.0f} s", file=out)
    time.sleep(60)
