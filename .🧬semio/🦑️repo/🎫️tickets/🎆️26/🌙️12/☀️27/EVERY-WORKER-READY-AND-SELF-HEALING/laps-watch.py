"""🔁️ Watches the replica daemons through their published activity.json: ends with a report at the given time, or at once when a daemon has started anew. Reads only. Usage: laps-watch.py <HH:MM> <machine>…"""
import json,sys,time
S='/Users/Shared/semio-store/v1/origins/g1-';M=sys.argv[2:];at=time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+sys.argv[1],'%Y-%m-%d %H:%M'));T={m:[] for m in M};f=lambda t:time.strftime('%T',time.localtime(t/1000))
def read(m):
    try:return json.load(open(S+m+'/activity.json'))
    except Exception:return None
first={m:(read(m) or {}).get('startedMs') for m in M};new=[]
while time.time()<at and not new:
    for m in M:
        a=read(m)
        if a is None:continue
        if a['startedMs']!=first[m]:new.append((m,f(a['startedMs'])))
        if a.get('turnMs') and (not T[m] or T[m][-1][1]!=a['turnMs']):T[m].append((f(a['wallMs']),a['turnMs']))
    time.sleep(20)
print(time.strftime('%T'),'STARTED ANEW' if new else 'as planned',new)
for m in M:print(m,'daemon since',f(first[m] or 0),'turns (seen at, s)',[(t,round(v/1000)) for t,v in T[m]][-12:],'longest',round(max((v for _,v in T[m]),default=0)/1000),'s')
