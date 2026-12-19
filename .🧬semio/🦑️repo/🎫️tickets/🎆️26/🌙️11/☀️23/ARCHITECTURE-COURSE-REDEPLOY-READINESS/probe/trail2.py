import json,sys,glob,collections
c=collections.Counter()
for f in sorted(glob.glob(sys.argv[1]+'/*.jsonl')):
    for l in open(f):
        d=json.loads(l)
        if d['ev']=='verdict':
            b=d.get('body','')
            st=json.loads(b[:b.find(',"receipt"')]+'}')['status'] if b.startswith('{"status"') and ',"receipt"' in b else b[:60]
            c[(d['command'] or {}).get('type') if d.get('command') else '?', d['status'], st]+=1
        elif d['ev'] in ('refused','failed'):
            c[d['ev']]+=1
            if d['ev']=='refused': print(f, d['text'][:200], d.get('sent','')[:600])
for k,v in sorted(c.items(), key=str): print(k,v)
