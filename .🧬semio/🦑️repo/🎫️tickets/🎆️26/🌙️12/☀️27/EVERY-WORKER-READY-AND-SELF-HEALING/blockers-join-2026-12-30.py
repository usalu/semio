"""🧮️ Joins the decisions of 30 December (decided-auto, decided-1..3 of the agents, overrule.json, proven.json) into 🗑️generated/plan-30.json for blockers-batch-30.ts: one main per cause with owner and a priority by cost. Entries accepted by this group and not seen for 5 days, themselves or through a joined report, are deferred."""
import json,time,collections
G='🗑️generated/';B={b['id']:b for b in json.load(open(G+'all-30.json'))['blockers']};now=time.time()*1000;day=lambda b:(now-b['lastAt'])/864e5
P={x['id']:x for x in json.load(open(G+'decided-auto.json'))}
for n in(1,2,3):
    for x in json.load(open(f'{G}decided-{n}.json')):
        assert x['decision']!='resolved';P[x['id']]=x
MERGE={'g1-m03-590':'g1-m03-602','g1-m03-593':'g1-m03-602','g1-m03-592':'g1-m03-602','g1-m03-572':'g1-m07-684'}
for a,m in MERGE.items():P[a]=dict(id=a,decision='duplicate',main=m)
P['g1-m17-318'].update(cause='The host warden ends readiness stages and builds when memory runs out (m02 and m15 again on 30 December).')
for i,o in json.load(open(G+'overrule.json')).items():P[i]=dict(id=i,decision='main',owner=o,cause=B[i]['summary'][:200])
for i,e in json.load(open(G+'proven.json')).items():P[i]=dict(id=i,decision='resolve',note=e)
def end(i):
    s=set()
    while i in P and P[i]['decision']=='duplicate' and i not in s:s.add(i);i=P[i]['main']
    return i
kids=collections.defaultdict(list)
for i,x in P.items():
    if x['decision']=='duplicate':x['main']=end(i);assert x['main']!=i and x['main'] in B,i;kids[x['main']].append(i)
for m in kids:
    if m in P and P[m]['decision'] in('deferred','resolve') and any(day(B[k])<=2 for k in kids[m]):print('main leaves the list although joined reports are new',m,P[m]['decision'])
R=[];cost=lambda m:sum(1+B[k]['confirmations'] for k in [m,*kids[m]] if day(B[k])<3)
for i,x in P.items():
    d=x['decision']
    if B[i]['status']!='open' and d!='resolve':continue
    if d in('main','accepted'):
        c=cost(i);o=x.get('owner','worker-readiness');p='p3' if o=='product' else 'p1' if c>=6 else 'p2'
        R.append(dict(id=i,decision='accepted',priority=p,owner=o,cost=c,note=f"Main entry of its cause. Owner: {o}. {x.get('cause') or x.get('note') or B[i]['summary'][:200]}"[:600]))
    elif d=='duplicate':R.append(dict(id=i,decision=d,main=x['main'],note=x.get('note') or f"Same cause as {x['main']}: {B[x['main']]['summary'][:200]}"))
    else:R.append(dict(id=i,decision=d,note=x.get('note') or f"Not seen for {day(B[i]):.0f} days, {B[i]['confirmations']} confirmation(s). Not proven fixed: a return adds a confirmation here."))
OURS=('26/12/27/EVERY-WORKER-READY','26/12/17/SATURATE')
for b in B.values():
    if b['status']=='accepted' and str(b.get('triageTicket')).startswith(OURS):
        last=min([day(b)]+[day(B[k]) for k in kids[b['id']]])
        if last>=5:R.append(dict(id=b['id'],decision='deferred',note=f'Not seen for {last:.0f} days. Not proven fixed: a return adds a confirmation here.'))
for r in R:r['seen']=B[r['id']]['lastAt']
R.sort(key=lambda r:(r['decision']!='accepted',r.get('priority','')));json.dump(R,open(G+'plan-30.json','w'),ensure_ascii=False,indent=1)
missing=[b['id'] for b in B.values() if b['status']=='open' and b['id'] not in P];print('open without decision',missing)
print(len(R),collections.Counter(r['decision'] for r in R),collections.Counter((r['priority'],r['owner']) for r in R if r['decision']=='accepted'))
print('accepted of others left:',sum(1 for b in B.values() if b['status']=='accepted')-sum(1 for r in R if B[r['id']]['status']=='accepted'))
