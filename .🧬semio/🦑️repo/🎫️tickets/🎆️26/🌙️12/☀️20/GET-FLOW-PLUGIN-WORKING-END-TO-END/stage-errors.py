"""🚨️ Prints only the real errors of a build log, each with its place: stage-errors.py <log> [lines per error]"""
import re, sys
lines = re.sub(r"\x1b\[[0-9;]*m", "", open(sys.argv[1], errors="replace").read()).splitlines()
depth = int(sys.argv[2]) if len(sys.argv) > 2 else 8
seen = set()
for index, line in enumerate(lines):
    if re.match(r"^(error(\[E\d+\])?: |RepoError|[A-Z]\w*Error: |Error: |error: script)|^\s*thread '.*panicked|\[admission-tempfail\] NOT RUN", line) and line[:200] not in seen:
        seen.add(line[:200])
        print("\n".join(part[:300] for part in lines[index:index + depth]), "\n--")
print("LAST", *[line[:300] for line in lines[-3:]], sep="\n  ")
