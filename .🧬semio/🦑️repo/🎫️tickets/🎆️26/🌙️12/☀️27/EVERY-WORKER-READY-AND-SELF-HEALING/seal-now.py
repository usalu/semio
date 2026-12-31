"""🔏️ One line per machine: last seal of its tools, behind since, the first refused import and the age of its sync process. Reads only. Usage: seal-now.py <m17,m10>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/g1-';f=lambda t,k='%T':time.strftime(k,time.localtime(t/1000)) if t else '-'
print(time.strftime('%T'))
for m in sys.argv[1].split(','):
    p=json.load(open(S+m+'/promoted.json'));q=S+m+'/promotion-failure.json';x=json.load(open(q)) if os.path.exists(q) and time.time()-os.path.getmtime(q)<1500 else None;a=json.load(open(S+m+'/activity.json'))
    print(m,'sealed',f(p['promotedAtMs']),'behind since',f(p.get('behindSinceMs')),'| sync since',f(a.get('startedMs'),'%d. %T'),'|',f"refused {f(x['updatedMs'])} "+next((l[60:330] for l in x['lines'] if 'is not promoted' in l),'no name') if x else 'no refusal')
