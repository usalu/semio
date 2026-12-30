"""🧮️ Joins the decided loop entries (plan-loop.json) and the grouped agent reports (groups-1..3.json) into one plan for blockers-apply.py. Writes nothing but 🗑️generated/plan-all.json and unpublished-edit-notices-2026-12-28.md."""
import json,time,collections,os
G='🗑️generated/';O={x['id']:x for x in json.load(open(G+'open.json'))['blockers']};now=time.time()*1000
DROP=set('g1-server-1303 g1-m11-861 g1-m10-1001 g1-m10-764 g1-m11-916 g1-m03-399 g1-m20-523 g1-m03-405 g1-m18-1098'.split())
MERGE={'g1-m11-854':'g1-m18-1232','g1-m10-888':'g1-m20-541','g1-m10-677':'g1-m18-645','g1-m11-600':'g1-m14-554','g1-m01-6':'g1-m14-554','g1-m11-950':'g1-m14-554','g1-m07-949':'g1-m21-671'}
OWN={'g1-m18-1232':'lean-builds'};P={};H={}
for n in(1,2,3):
    for g in json.load(open(f'{G}groups-{n}.json')):
        m=MERGE.get(g['main'],g['main']);H.setdefault(m,(g['cause'],OWN.get(m,g['owner'])))
        for i in g['duplicates']+([g['main']] if m!=g['main'] else []):
            if i not in DROP:P[i]=('duplicate',f"Same cause as {m}: {g['cause']}",m)
H['g1-m14-554']=(H['g1-m14-554'][0],'change-sets')
L={x['id']:x for x in json.load(open(G+'plan-loop.json'))}
for i,x in L.items():
    m=MERGE.get(x.get('main') or '',x.get('main'))
    if i in MERGE:P[i]=('duplicate',f"Same cause as {MERGE[i]}: a half-arrived change.",MERGE[i])
    elif x['decision']!='keep':P[i]=(x['decision'],x['note'],m)
for a,b in{'g1-m21-365':'fast-landings','g1-m11-949':'fast-landings','g1-m21-671':'fast-landings'}.items():H[a]=(O[a]['summary'][:120],b)
singles=[x for i,x in O.items() if i not in P and i not in H and i not in L]
for x in singles:
    d=(now-x['lastAt'])/864e5
    if d>4 and x['confirmations']<=1:P[x['id']]=('deferred',f"Not seen again for {d:.0f} days, {x['confirmations']} confirmation(s). Not proven fixed: a return adds a confirmation here.",None)
for i,(c,o) in H.items():
    if i in P:continue
    P[i]=('accepted',f"Main entry of its cause. Owner: {o}. {c}",None)
def end(i,s=()):
    d=P.get(i)
    return i if d is None or d[0]!='duplicate' else end(d[2],s+(i,)) if d[2] not in s else i
for i,(d,n,m) in list(P.items()):
    if d=='duplicate':assert end(m)!=i,i;P[i]=(d,n,end(m))
R=[dict(id=i,decision=d,note=n[:600],**({'main':m} if m else {})) for i,(d,n,m) in P.items() if i in O];assert all(r['main'] in O for r in R if 'main' in r)
R.sort(key=lambda r:r['decision']!='accepted');json.dump(R,open(G+'plan-all.json','w'),ensure_ascii=False,indent=1)
print(len(O),collections.Counter(r['decision'] for r in R),'left open',len(O)-len(R))
E=[x for x in O.values() if x['summary'].startswith('Edit of ')];open('unpublished-edit-notices-2026-12-28.md','w').write('# ✍️ Edits that are not live, one notice each\n\nJoined under g1-server-1920 on 28 December. `repo blocker show <id>` has the detail. The work itself was not touched.\n\n'+'\n'.join(f"- {x['id']}, {time.strftime('%d %b %H:%M',time.localtime(x['firstAt']/1000))}: {x['summary'].split(' / ')[0]}" for x in sorted(E,key=lambda x:x['firstAt']))+'\n');print(len(E),'notices saved')
