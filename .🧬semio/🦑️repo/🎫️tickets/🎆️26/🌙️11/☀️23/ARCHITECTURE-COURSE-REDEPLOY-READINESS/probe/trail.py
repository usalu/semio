import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])]
t0=rows[0]['t']
for r in rows:
    if r['ev']=='trace':
        print(r['t']-t0,'  TRACE',r['text'][:260]); continue
    c=r.get('command') or {}
    if not isinstance(c,dict): c={}
    a=c.get('answer')
    print(r['t']-t0, r['ev'], r.get('kind') or r.get('quiz') or '', r.get('index',''), c.get('type',''),c.get('task',''),c.get('id',''), r.get('status',''), r.get('why',''), r.get('pending',''), (r.get('body','')[:60] if r['ev']=='verdict' and r.get('status')!=200 else ''), json.dumps(a)[:80] if a else '')
