import json,time,sys
R='/Users/Shared/semio-store/v1/origins/'
W=['g1-m08','g1-m10','g1-m11','g1-m14','g1-m16','g1-m18','g1-m20','g1-m02','g1-m15']
def j(o):
    try:return json.load(open(R+o+'/attest.json'))
    except Exception:return None
def cur(a):return {o:(v['segment'],v['bytes']) for o,v in (a.get('cursors') or {}).items()}
def covers(need,have):return [o for o,v in need.items() if have.get(o,(0,0))<v]
hub=[];seen={w:None for w in W};rows=[]
end=time.time()+240
while time.time()<end:
    a=j('g1-server')
    if a and (not hub or hub[-1][0]!=a['wallMs']):hub.append((a['wallMs'],cur(a)))
    for w in W:
        a=j(w)
        if not a or a['wallMs']==seen[w]:continue
        seen[w]=a['wallMs'];have=cur(a);t=a['wallMs']
        past=[h for h in hub if h[0]<=t]
        if not past:continue
        ok=[h[0] for h in past if not covers(h[1],have)]
        lag=(t-ok[-1])/1000 if ok else (t-past[0][0])/1000
        rows.append((w,lag,bool(ok),covers(past[-1][1],have)))
    time.sleep(2)
import collections,statistics
print('hub attests',len(hub),'span',(hub[-1][0]-hub[0][0])/1000)
for w in W:
    r=[x for x in rows if x[0]==w]
    if not r:print(w,'no new attestation');continue
    v=sorted(x[1] for x in r)
    miss=collections.Counter(o for x in r for o in x[3])
    print(w,'attests',len(r),'lag s median',round(v[len(v)//2]),'max',round(v[-1]),'over 8s',sum(x>8 for x in v),'never covered',sum(not x[2] for x in r),'missing origins',miss.most_common(3))
