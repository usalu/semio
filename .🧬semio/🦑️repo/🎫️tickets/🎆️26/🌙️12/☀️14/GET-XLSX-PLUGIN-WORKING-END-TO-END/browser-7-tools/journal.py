import json,glob,os,pickle
cache='journal3.pickle'
state=pickle.load(open(cache,'rb')) if os.path.exists(cache) else {'seen':{},'rows':{}}
for seg in glob.glob('/Volumes/semio-store/v1/origins/*/segments/*.jsonl'):
    start=state['seen'].get(seg,0)
    size=os.path.getsize(seg)
    if size<=start: continue
    origin=seg.split('/origins/')[1].split('/')[0]
    with open(seg,'rb') as h:
        h.seek(start); data=h.read()
    end=data.rfind(b'\n')+1
    for line in data[:end].split(b'\n'):
        if b'.ts' not in line and b'.tsx' not in line: continue
        try: r=json.loads(line)
        except Exception: continue
        p=r.get('path','')
        if p.endswith(('.ts','.tsx')) and r.get('sha256'):
            at=int(r['hlc'].split('-')[0])
            rows=state['rows'].setdefault(p,set())
            rows.add((at,origin,r['sha256']))
            if r.get('base'): rows.add((at-1,origin,r['base']))
    state['seen'][seg]=start+end
pickle.dump(state,open(cache,'wb'))
json.dump({p:[[t,o,s] for t,o,s in sorted(v,reverse=True) if t>1797800000000] for p,v in state['rows'].items()},open('journal.json','w'))
