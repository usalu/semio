"""📏 Read only: one line every 30 s until <HH:MM>: the bound of the cache's index, the store's own count, the free disk, and the limit 28 GiB free would give."""
import json, os, sys, time

S = os.path.expanduser("~/.cache/semio/cas/v1/")
G = 2**30
while time.strftime("%H:%M") < sys.argv[1]:
    try:
        bound, used = (json.load(open(S + name)) for name in ("server-bound.json", "usage.json"))
        disk = os.statvfs("/System/Volumes/Data")
        free = disk.f_bavail * disk.f_frsize
        print(time.strftime("%H:%M:%S"), "bound", round(bound["bytes"] / G, 1), "store", round(used["bytes"] / G, 1), "free", round(free / G, 1), "limit by rule", round((used["bytes"] + free) / G - 28, 1), flush=True)
    except (OSError, ValueError, KeyError) as error:
        print(time.strftime("%H:%M:%S"), "no reading", type(error).__name__, flush=True)
    time.sleep(30)
