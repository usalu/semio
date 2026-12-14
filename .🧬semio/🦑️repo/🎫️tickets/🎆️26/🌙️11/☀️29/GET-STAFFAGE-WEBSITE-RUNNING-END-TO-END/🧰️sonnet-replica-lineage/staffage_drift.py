import os,sys,json,glob,time,hashlib,collections
V='/Volumes/semio-store/v1/';R='/Users/ueli/Documents/semio/'
keys=[b'staffage',b'SINGLE-FAMILY-HOUSES']
pre=('🎓️teaching/🏛️architecture/🧍️staffage/','.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/')
rows=collections.defaultdict(list)
for f in sorted(glob.glob(V+'origins/*/segments/*.jsonl')):
    try:
        if os.path.getmtime(f)<time.time()-86400*int(sys.argv[2]): continue
    except OSError: continue
    with open(f,'rb') as fh:
        for l in fh:
            if not any(k in l for k in keys): continue
            try:e=json.loads(l)
            except Exception: continue
            p=e.get('path')
            if p and p.startswith(pre):
                a=e['hlc'].split('-',2)
                rows[p].append((int(a[0]),int(a[1]),a[2],e.get('operation'),e.get('sha256'),e.get('base')))
out=[]
for p,r in rows.items():
    r.sort()
    head=r[-1]
    try: loc=hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except Exception: loc=None
    hsha=head[4] if head[3]=='put' else None
    if loc==hsha: continue
    shas=[x[4] for x in r if x[3]=='put']
    pos=shas.index(loc) if loc in shas else -1
    chain=[x[4] for x in r if x[3]=='put']
    desc=False
    if loc in shas:
        cur=hsha;seen=set()
        bases={x[4]:x[5] for x in r if x[3]=='put'}
        while cur and cur not in seen:
            if cur==loc: desc=True;break
            seen.add(cur);cur=bases.get(cur)
    out.append(dict(path=p,head=(head[3],hsha and hsha[:8],head[2],time.strftime('%d %H:%M',time.localtime(head[0]/1000))),local=loc and loc[:8],localInJournal=pos>=0,headDescendsFromLocal=desc,puts=len(shas)))
json.dump(out,open(sys.argv[1],'w'),ensure_ascii=False,indent=1)
print(len(rows),'paths;',len(out),'differ')
