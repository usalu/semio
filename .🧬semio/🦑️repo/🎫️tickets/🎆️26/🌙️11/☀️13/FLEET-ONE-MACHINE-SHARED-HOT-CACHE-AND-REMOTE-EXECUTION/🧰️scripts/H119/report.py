#!/usr/bin/env python3
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])]
print(len(rows),"files;",sum(1 for r in rows if r['unobserved']),"with unobserved;",sum(1 for r in rows if r['exit'] or r['status']!='ran'),"failing/timeout")
for r in rows:
    if r['unobserved']: print("UNOBS",r['file'][-70:],r['unobserved'][:3])
