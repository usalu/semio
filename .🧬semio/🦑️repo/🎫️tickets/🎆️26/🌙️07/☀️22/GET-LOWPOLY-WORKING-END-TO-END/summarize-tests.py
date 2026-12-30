"""Per-suite results of a cargo test log: python3 -I summarize-tests.py <log>"""
import re,sys
rows=[];name=None
for line in open(sys.argv[1],errors="replace"):
    m=re.match(r"\s+Running (.*?) \((.*)\)",line)
    if m:
        crate=re.search(r"build/(semio-[a-z0-9-]+)/",m.group(2))
        target=re.search(r"out/([a-z0-9_]+)-[0-9a-f]+$",m.group(2))
        name=(crate.group(1).replace("semio-s-artifact-lowpoly-lowpoly-","").replace("semio-framework-","fw-") if crate else "?")+" "+(m.group(1) if m.group(1).startswith("unittests") else (target.group(1) if target else m.group(1)))
    m=re.match(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored",line)
    if m and name: rows.append((name,m.group(2),m.group(3),m.group(4))); name=None
for r in rows: print(" | ".join(r))
print("total",sum(int(r[1]) for r in rows),"passed",sum(int(r[2]) for r in rows),"failed",sum(int(r[3]) for r in rows),"ignored")
