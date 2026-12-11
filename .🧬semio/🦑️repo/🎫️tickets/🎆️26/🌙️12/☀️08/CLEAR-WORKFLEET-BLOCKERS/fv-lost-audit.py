#!/usr/bin/env python3
"""FV: classify every .cache/f/lost copy: was its content ever published at that path (older than the winner), published elsewhere, or unique."""
import json,glob,os,hashlib,sys,collections,time
W='/Users/ueli/Documents/semio/';L=W+'.cache/f/lost/'
since=float(sys.argv[1]) if len(sys.argv)>1 else 0
items=[]
for d in os.listdir(L):
    p=L+d
    for r,_,fs in os.walk(p):
        for x in fs:
            lp=os.path.join(r,x)
            if os.stat(lp).st_mtime<since: continue
            items.append((d,lp[len(p)+1:],lp))
paths={rel for _,rel,_ in items}
hist=collections.defaultdict(list);allsha=set()
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if os.path.basename(f).startswith('._'): continue
    o=f.split('/')[-3]
    for l in open(f,'rb'):
        try:e=json.loads(l)
        except: continue
        s=e.get('sha256')
        if s:
            allsha.add(s)
            if e['path'] in paths: hist[e['path']].append((e['hlc'],s,o,e.get('base')))
out=[];c=collections.Counter()
for d,rel,lp in items:
    lsha=hashlib.sha256(open(lp,'rb').read()).hexdigest()
    h=hist.get(rel,[])
    older=[x for x in h if x[1]==lsha and x[0]<d]
    anyp=[x for x in h if x[1]==lsha]
    disk=W+rel
    dsha=hashlib.sha256(open(disk,'rb').read()).hexdigest() if os.path.exists(disk) else None
    if lsha==dsha: k='disk-equals-lost(already restored)'
    elif older: k='older-version-of-path(published before winner)'
    elif anyp: k='same-content-published-at-path-but-not-older'
    elif lsha in allsha: k='published-at-other-path'
    else: k='UNIQUE(never in available journal)'
    c[k]+=1
    out.append((k,d,rel,lsha,dsha))
print(c)
os.makedirs(os.path.dirname(__file__)+'/🗑️generated/fv',exist_ok=True)
json.dump(out,open(os.path.dirname(os.path.abspath(__file__))+'/🗑️generated/fv/lost-audit.json','w'),ensure_ascii=False)
for k,d,rel,ls,ds in out:
    if k.startswith('UNIQUE'): print(k[:6],d,rel[-120:])
