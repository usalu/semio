"""🔧️ Watches how the workers renew their tools after a landing and names the first workspace runs that end. Reads published records only. Usage: renewal-watch.py <HH:MM:SS landed> <HH:MM end>"""
import json,os,re,sys,time
S='/Users/Shared/semio-store/v1/origins/';day=time.strftime('%Y-%m-%d ');L=time.mktime(time.strptime(day+sys.argv[1],'%Y-%m-%d %H:%M:%S'));E=time.mktime(time.strptime(day+sys.argv[2],'%Y-%m-%d %H:%M'));say=lambda *a:print(time.strftime('%T'),*a,flush=True)
J=lambda m,f:json.load(open(S+m+'/'+f));M=[m for m in sorted(os.listdir(S)) if re.match(r'g1-m\d+$',m) and os.path.exists(S+m+'/serving.json') and time.time()-os.path.getmtime(S+m+'/serving.json')<3600];seen={};runs=set();behind=set()
for m in M:
    try:runs|={(m,r['stage'],r['endedMs']) for r in J(m,'ready-timings.json')['runs']}
    except Exception:pass
while time.time()<E:
    for m in M:
        try:v=J(m,'serving.json')['verdict']
        except Exception:continue
        if v['reason']!='sealed':behind.add(m)
        k=(v['reason'],v['detail'][:12] if re.match('[0-9a-f]{12}',v['detail'] or '') else '')
        if seen.get(m)!=k:say(m,v['reason'],k[1],'' if v['reason']=='sealed' else v['en'][-120:].replace('\n',' '));seen[m]=k
        p=S+m+'/promotion-failure.json'
        if os.path.exists(p):
            try:r=J(m,'promotion-failure.json')
            except Exception:r=None
            if r and r['updatedMs']/1000>L and seen.get((m,'f'))!=r['updatedMs']:
                c=next((l for l in r['lines'] if 'not promoted:' in l and 'candidate' not in l),r['lines'][-1])[-210:]
                if seen.get((m,'c'))!=c:say(m,'PROMOTION FAILED',c)
                seen[(m,'f')]=r['updatedMs'];seen[(m,'c')]=c
        try:R=J(m,'ready-timings.json')['runs']
        except Exception:R=[]
        for r in R:
            k=(m,r['stage'],r['endedMs'])
            if k not in runs:runs.add(k);say(m,'RUN',r['stage'],r['outcome'],r['seconds'],'s',((r.get('cause') or {}).get('summary') or '')[:260])
    time.sleep(20)
say('end:',{m:seen.get(m) for m in M},'| were behind at some time:',sorted(behind))
