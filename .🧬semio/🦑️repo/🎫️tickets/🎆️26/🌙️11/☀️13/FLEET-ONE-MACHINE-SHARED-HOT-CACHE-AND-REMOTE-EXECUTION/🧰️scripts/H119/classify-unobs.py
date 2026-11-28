#!/usr/bin/env python3
"""For every unobserved test, say how it is declared (isolated registration, skipIf-able early return, other)."""
import json,sys,re,os
rows=[json.loads(l) for l in open(sys.argv[1])]
for r in rows:
    if not r['unobserved']: continue
    src=open(r['file']).read()
    for n in r['unobserved']:
        short=n.split(" > ")[-1]
        i=src.find(short)
        ctx=src[max(0,i-140):i] if i>=0 else ""
        kind="isolated" if "registerIsolatedBuildTestV1" in ctx else "other"
        print(kind,"|",r['file'].split("📚️library/")[-1][:90],"|",short[:90])
