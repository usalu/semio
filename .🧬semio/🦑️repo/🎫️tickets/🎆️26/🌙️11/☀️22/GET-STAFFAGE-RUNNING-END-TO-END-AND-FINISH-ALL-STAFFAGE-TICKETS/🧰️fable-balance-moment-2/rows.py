"""🧾️ Compares the rows of two runs of the silhouette guard (`measure.ts --poses`): rows.py <before> <after> prints how many rows pass and fail in each and names every row that went from PASS to FAIL."""
import re
import sys


def rows(path):
    out = {}
    for line in open(path, encoding="utf8"):
        m = re.match(r"(\S+ 1:\d+ \S+) .* (PASS|FAIL)\s*$", line)
        if m:
            out[m.group(1)] = m.group(2)
    return out


before, after = rows(sys.argv[1]), rows(sys.argv[2])
worse = [row for row, verdict in after.items() if verdict == "FAIL" and before.get(row) == "PASS"]
count = lambda table, verdict: sum(1 for value in table.values() if value == verdict)
print(f"before {count(before, 'PASS')} PASS {count(before, 'FAIL')} FAIL, after {count(after, 'PASS')} PASS {count(after, 'FAIL')} FAIL, PASS to FAIL {len(worse)}{': ' + ', '.join(worse[:6]) if worse else ''}")
