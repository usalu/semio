"""H151: prints the [DEBUG] H151 lines and non-script lines of a proof row. usage: show.py <jsonl> [limit]"""
import json,sys
r=json.loads(open(sys.argv[1]).readline());lim=int(sys.argv[2]) if len(sys.argv)>2 else 3000
print({k:v for k,v in r.items() if k not in('output','tail')})
for l in r.get('output','').split('\n'):
    if l.startswith('[script]') or l.startswith('[budget]'): continue
    print(l[:lim])
