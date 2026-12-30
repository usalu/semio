"""🎯️ Hits and misses the build cache answered in a window, from its own minute lines (`load profile of 60 s ... statuses 200:n 404:n`): a 200 is a read or a stored write, a 404 a miss. Local times. Usage, from the checkout root on the hub: python3 -I cache-hits.py <YYYY-MM-DD> <HH:MM> <HH:MM>"""
import glob, re, sys, time

day, start, end = sys.argv[1:4]
at = lambda clock: time.mktime(time.strptime(f"{day} {clock}", "%Y-%m-%d %H:%M"))
low, high = at(start), at(end)
total = {}
minutes = 0
seen = set()
for path in sorted(glob.glob(".cache/f/sidecars/build-cache.log*")):
    for line in open(path, errors="replace"):
        if "load profile of" not in line:
            continue
        stamp = line[:19]
        try:
            when = time.mktime(time.strptime(stamp, "%Y-%m-%dT%H:%M:%S")) - time.timezone
        except ValueError:
            continue
        if not low <= when < high or line[:24] in seen:
            continue
        seen.add(line[:24])
        minutes += 1
        for name, count in re.findall(r"\b(health|read|write) (\d+) \(", line.split(" / ")[0]):
            total[name] = total.get(name, 0) + int(count)
        for code, count in re.findall(r"\b(\d{3}):(\d+)", line.split("statuses", 1)[1].split(" / ")[0]):
            total[code] = total.get(code, 0) + int(count)
reads, misses = total.get("read", 0), total.get("404", 0)
print(day, start, end, "minutes", minutes, total)
if reads:
    print(f"reads {reads}, not found {misses}, found {100 * (reads - misses) / reads:.1f} %, reads per minute {reads / max(1, minutes):.0f}")
