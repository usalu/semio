"""🧮️ Ranks the causes of the blocker journals by what still happens: joins duplicates to their main entry and counts reports and confirmations by people since a time, the machines and the hours in which they fell. Reads only. Usage: blockers-cost-2026-12-30.py ["2026-12-29 00:00"] [rows] [full]"""
import json,glob,collections,time,sys,os
R=os.path.expanduser('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🚧️blockers/')
since=time.mktime(time.strptime(sys.argv[1] if len(sys.argv)>1 else '2026-12-29 00:00','%Y-%m-%d %H:%M'))*1000;rows=int(sys.argv[2]) if len(sys.argv)>2 else 40;full=len(sys.argv)>3
E=[]
for f in glob.glob(R+'*.jsonl'):
    for l in open(f,errors='replace'):
        try:e=json.loads(l)
        except ValueError:continue
        E.append((e['data']['at'],e['kind'].split('.')[1],e['data']))
E.sort(key=lambda x:x[0]);B={};up={};hits=collections.defaultdict(list)
for at,k,d in E:
    i=d['blocker']
    if k=='report':B[i]={**d,'status':'open','note':''};hits[i].append((at,d['origin'],d.get('agent'),d.get('severity'),d['summary']))
    elif i in B:
        if k=='confirm':
            hits[i].append((at,d['origin'],d.get('agent'),None,d.get('note') or ''))
            if B[i]['status'] in('resolved','deferred'):B[i]['status']='open'
        elif k=='resolve':B[i]['status']='resolved'
        else:
            B[i]['status']=d['decision'];B[i]['note']=d.get('note') or B[i]['note'];B[i]['priority']=d.get('priority')
            of=d.get('duplicateOf') or d.get('main') or d.get('of')
            if d['decision']=='duplicate' and of:up[i]=of
def end(i):
    s=set()
    while i in up and B.get(i,{}).get('status')=='duplicate' and i not in s:s.add(i);i=up[i]
    return i
G=collections.defaultdict(list)
for i,h in hits.items():
    for x in h:
        if x[0]>=since:G[end(i)].append((*x,i))
print('status now',collections.Counter(b['status'] for b in B.values()),'| events since',sum(map(len,G.values())),'| duplicate keys',sorted({k for a,k2,d in E if k2=='triage' for k in d}))
last={}
for at,k,d in E:last[d['origin']]=at
print('journal last heard',{o[3:]:time.strftime('%d %H:%M',time.localtime(a/1000)) for o,a in sorted(last.items())})
T=lambda a:time.strftime('%d %H:%M',time.localtime(a/1000))
for i,h in sorted(G.items(),key=lambda x:(-len({y[1] for y in x[1]})*len(x[1])))[:rows]:
    b=B.get(i,{});h.sort();print(f"\n{i} [{b.get('status')} {b.get('priority')}] events {len(h)}, machines {sorted({x[1][3:] for x in h})}, people {len({x[2] for x in h})}, hours {len({x[0]//36e5 for x in h})}, last {T(h[-1][0])}\n  {b.get('summary','')[:220]}\n  note: {b.get('note','')[:300]}")
    if full:
        for x in h[-4:]:print('   -',T(x[0]),x[1],x[4][:260].replace('\n',' '))
