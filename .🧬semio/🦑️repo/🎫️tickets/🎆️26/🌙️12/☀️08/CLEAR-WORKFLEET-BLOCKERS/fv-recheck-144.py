import json,glob,time,hashlib,os,collections
root='/Users/ueli/Documents/semio/'
D='🗑️generated/fv/'
rows={r['path']:r for r in json.load(open(D+'stale-heads-0500.json'))}
idx=json.load(open(D+'restore-index-0500.json'))
paths={x['path'] for x in idx}
ev=collections.defaultdict(list)
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,errors='replace'):
        try:j=json.loads(l)
        except:continue
        p=j.get('path')
        if p in paths and j.get('operation') in('put','delete'):ev[p].append((j['hlc'],o,j['operation'],j.get('sha256'),j.get('base')))
out=[]
for x in idx:
    p=x['path'];r=rows[p];S=r['head'][3];M=r['mid'][3];hh=r['head']
    e=sorted(ev[p])
    before=[m for m in e if m[0]<hh[0] and m[2]=='put' and m[1]!=hh[1]]
    last=before[-1] if before else None
    fp=last is not None and last[3]==S
    strong=fp and last[4] is not None and last[4][:8]==M[:8]
    after=[m for m in e if m[0]>hh[0]]
    try:disk=hashlib.sha256(open(root+p,'rb').read()).hexdigest()
    except Exception:disk=None
    cur=e[-1] if e else None
    out.append(dict(strong=strong,lastby=last and last[1],lastbase=last and (last[4] or '')[:8],path=p,S=S,M=M,fp=fp,disk=disk,last_other=last and [last[0][:13],last[1],last[3][:8]],after=[[m[0][:13],m[1],m[2],(m[3] or '')[:8]] for m in after],owner=x['owner'],reverter=x['reverter']))
json.dump(out,open(D+'recheck-144.json','w'),ensure_ascii=False)
c=collections.Counter()
for o in out:
    st=('fpstrong' if o['strong'] else 'fpweak') if o['fp'] else 'true'
    d='disk=M' if o['disk']==o['M'] else 'disk=S' if o['disk']==o['S'] else 'disk=other'
    c[(st,d)]+=1
print(c)
