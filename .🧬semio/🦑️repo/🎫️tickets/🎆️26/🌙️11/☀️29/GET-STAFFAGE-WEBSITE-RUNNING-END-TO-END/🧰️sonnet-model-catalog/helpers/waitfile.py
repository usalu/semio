"""Waits for a pattern in a file: waitfile.py <file> <pattern> <seconds>; prints the matching lines."""
import re, sys, time
end = time.time() + float(sys.argv[3])
while time.time() < end:
    try: t = open(sys.argv[1]).read()
    except Exception: t = ""
    if re.search(sys.argv[2], t): break
    time.sleep(2)
print("\n".join(l[:300] for l in t.splitlines() if re.search(r"quick\]|rror|" + sys.argv[2], l)))
