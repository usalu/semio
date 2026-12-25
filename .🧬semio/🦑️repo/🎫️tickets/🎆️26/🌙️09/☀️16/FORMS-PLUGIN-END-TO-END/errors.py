"""🔎️ Prints every distinct compiler error of a build log, shortened: errors.py <log> [lines per error] [maximum errors]"""
import re, sys
text = open(sys.argv[1], errors="replace").read()
lines, most = int(sys.argv[2]) if len(sys.argv) > 2 else 12, int(sys.argv[3]) if len(sys.argv) > 3 else 60
seen = set()
for match in re.finditer(r"(?ms)^error(?:\[E\d+\])?: .*?(?=^(?:error|warning)|^\s*(?:Checking|Compiling) |\Z)", text):
    rows = match.group(0).split("\n")
    place = next((row for row in rows if "--> " in row), "")
    if "could not compile" in rows[0] or (rows[0], place) in seen:
        continue
    seen.add((rows[0], place))
    if len(seen) <= most:
        print("\n".join(row[:260] for row in rows[:lines] if row.strip() not in ("", "|")))
print(len(seen), "distinct errors")
