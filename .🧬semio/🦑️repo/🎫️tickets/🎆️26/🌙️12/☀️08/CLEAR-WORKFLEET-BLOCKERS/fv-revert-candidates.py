import json,glob,collections,hashlib,os,time,sys
root='/Users/ueli/Documents/semio/'
D='🗑️generated/fv/'
r=json.load(open(root+'.cache/f/verify-report.json'))['report']
want={x['path'] for x in r['drift'] if x['kind']=='content'}
for x in json.load(open(D+'recheck-144.json')):want.add(x['path'])
want|=set(json.load(open(D+'false-restores.json')))
ev=collections.defaultdict(list)
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    o=f.split('/')[-3]
    for l in open(f,errors='replace'):
        try:j=json.loads(l)
        except:continue
        if j.get('path') in want and j.get('operation')=='put':ev[j['path']].append((j['hlc'],o,j['sha256'],j.get('base')))
out=[]
for p in sorted(want):
    e=sorted(ev[p]);
    if not e:continue
    try:disk=hashlib.sha256(open(root+p,'rb').read()).hexdigest()
    except Exception:continue
    head=e[-1]
    if disk==head[2]:continue
    idx=[i for i,m in enumerate(e) if m[2]==disk]
    if not idx:continue
    i=idx[-1]
    after=[m for m in e[i+1:] if m[2]!=disk]
    out.append(dict(path=p,disk=disk,head=head[2],headby=head[1],headhlc=head[0],lastdisk=[e[i][0],e[i][1]],after=[[m[0],m[1],m[2][:8]] for m in after]))
json.dump(out,open(D+'revert-candidates.json','w'),ensure_ascii=False)
print(len(out))
c=collections.Counter((o['lastdisk'][1],tuple(sorted({a[1] for a in o['after']}))) for o in out)
for k,v in c.most_common():print(v,k)
