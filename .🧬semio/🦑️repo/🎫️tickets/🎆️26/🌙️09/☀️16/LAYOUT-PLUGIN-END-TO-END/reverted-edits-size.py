"""📏️ Read-only: sizes each reverted edit of one origin against the live file. Reads the output of reverted-edits-audit.py. Usage: reverted-edits-size.py <audit-output> <origin>"""
import difflib, os, re, sys
rows = []
for line in open(sys.argv[1], encoding="utf8"):
    m = re.match(r"(lost|older) (\d+ [\d:]+) (\S+) ([0-9a-f]+) (.*)$", line.rstrip("\n"))
    if not m or m[3] != sys.argv[2]: continue
    blob = f"/Volumes/semio-store/v1/blobs/{m[4][:2]}/{m[4]}"
    if not os.path.isfile(blob): rows.append((0, 0, m[2], "no blob", m[5])); continue
    read = lambda p: open(p, encoding="utf8", errors="replace").read().splitlines()
    d = [x for x in difflib.unified_diff(read(m[5]), read(blob), lineterm="", n=0) if x[:1] in "+-" and x[:3] not in ("+++", "---")]
    rows.append((sum(x[0] == "+" for x in d), sum(x[0] == "-" for x in d), m[2], m[4], m[5]))
for plus, minus, when, blob, path in sorted(rows, key=lambda r: r[0] - 3 * r[1], reverse=True): print(f"+{plus} -{minus} {when} {blob[:12]} {path}")
