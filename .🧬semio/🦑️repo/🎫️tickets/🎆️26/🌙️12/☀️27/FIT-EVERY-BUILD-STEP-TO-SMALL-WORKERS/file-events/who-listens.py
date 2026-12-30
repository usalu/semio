"""👂️ Which long-running programs of this account show macOS's file event code in their threads. Reads only (`sample`, a tenth of a second each). A program without such a thread at that moment may still listen; one that refuses is listed as refused."""
import re, subprocess, sys, time
minimum = float(sys.argv[1]) if len(sys.argv) > 1 else 1800
rows = []
for line in subprocess.run(["ps", "-Awwo", "pid=,ppid=,uid=,etime=,time=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
    p = line.split(None, 5)
    if len(p) < 6 or p[2] != "501": continue
    d, _, r = p[3].rpartition("-"); s = 0
    for x in r.split(":"): s = s * 60 + int(x)
    s += int(d or 0) * 86400
    if s >= minimum and not re.match(r"/System/|/usr/|\(|/bin/(zsh|sh|bash)|sleep |tail |grep |-?zsh|login", p[5]) and re.search(r"/bun |/repo |fsmonitor|/node ", p[5]) and "Applications" not in p[5].split(" ")[0]: rows.append((s, p))
rows.sort(reverse=True); start = time.time(); refused = 0; checked = 0
for s, p in rows:
    if time.time() - start > 95: print("stopped after", checked, "of", len(rows)); break
    try: t = subprocess.run(["sample", p[0], "0.1", "-mayDie", "-file", "/dev/stdout"], capture_output=True, text=True, errors="replace", timeout=12).stdout
    except subprocess.TimeoutExpired: refused += 1; continue
    checked += 1
    if len(t) < 500: refused += 1; continue
    marks = sorted(set(re.findall(r"FSEvents[A-Za-z_]*|fsevents[A-Za-z_.]*|CFThreadLoop|CFRunLoopRun\b", t)))
    if any("sevent" in m.lower() for m in marks) or "CFThreadLoop" in marks: print(f"{s/3600:6.1f} h pid {p[0]} parent {p[1]} cpu {p[4]} {marks[:6]} {p[5].replace('/Users/ueli/','~/')[:70]} … {p[5][-80:]}")
print("checked", checked, "refused or empty", refused, "of", len(rows))
