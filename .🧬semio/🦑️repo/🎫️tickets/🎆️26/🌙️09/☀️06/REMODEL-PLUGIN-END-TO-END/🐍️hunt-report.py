"""🩺️ Prints the refresh and import records of the first hang a hunt has written. Usage: hunt-report.py <generated folder>"""
import glob, re, sys
files = glob.glob(sys.argv[1] + "/hunt-e*/stacks.log")
if not files: print("no hang yet"); sys.exit()
seq = []
for e in re.split(r"\n\n(?=\d+ )", open(files[0], errors="replace").read()):
    p = e.split(None, 2)
    if len(p) > 1 and p[0].isdigit(): seq.append((int(p[0]), p[1], e))
print(files[0][-20:], len(seq))
for t, k, e in [x for x in seq if x[1] == "IMPORT"][-5:]: print(e[:80].replace("\n", " "))
r = [(t, e) for t, k, e in seq if k == "REFRESH"]
if r:
    print("refresh", len(r), r[0][0], r[-1][0], [r[i + 1][0] - r[i][0] for i in range(max(0, len(r) - 10), len(r) - 1)])
    print(re.sub(r"http://[^/]+/assets/[^:]+", "", r[-1][1])[:1700])
