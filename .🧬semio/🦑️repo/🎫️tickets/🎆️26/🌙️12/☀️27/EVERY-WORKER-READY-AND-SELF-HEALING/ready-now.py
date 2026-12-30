"""🚦️ Every worker's readiness from its own record: state, holds, what is withheld, date of its last timed native run, and each stage run of the last N hours (default 24) that did not pass, joined by cause. Reads published records only."""
import json,os,sys,time,collections
S='/Users/Shared/semio-store/v1/origins/';H=float(sys.argv[1]) if len(sys.argv)>1 else 24;now=time.time()*1000
def load(p):
    try:return json.load(open(p))
    except (OSError,ValueError):return None
def day(ms):return time.strftime('%d.%m %H:%M',time.localtime(ms/1000)) if ms else '-'
allc=collections.defaultdict(lambda:[0,0,set(),0])
for o in sorted(os.listdir(S)):
    r=load(S+o+'/ready.json')
    if not r: print(f'\n## {o}: no record');continue
    a=load(S+o+'/attest.json') or {};d=r.get('degraded') or {}
    print(f"\n## {o} {r['state']} ready={r.get('ready')} stage={r.get('stage')} updated {day(r.get('updatedMs'))} attest {day(a.get('wallMs'))} ground={a.get('publishGround')}")
    print('   holds:',','.join(h['stage']+':'+h['state']+':'+str(h.get('reason')) for h in r.get('holds') or []) or '-','| degraded:',d.get('stage'),'withheld',d.get('capabilitiesWithheld'),'skipped',d.get('skippedStages'))
    f=r.get('refusal') or r.get('fault')
    if r['state']!='ready' or f: print('   reason:',str((r.get('reason') or {}).get('en'))[:400],'| fault',json.dumps(f,ensure_ascii=False)[:400])
    runs=(load(S+o+'/ready-timings.json') or {}).get('runs') or []
    n=[x for x in runs if x['stage']=='native'];print('   last native run:',day(n[-1]['endedMs'])+' '+str(n[-1].get('outcome')) if n else 'none kept (oldest run kept '+day(runs[0]['startedMs'] if runs else 0)+')')
    last={x['stage']:x for x in runs};print('   last per stage:',' '.join(f"{k}={v.get('outcome')}@{day(v.get('endedMs'))}" for k,v in last.items()))
    for x in runs:
        if x.get('outcome')!='ok' and now-(x.get('endedMs') or 0)<H*36e5:
            c=x.get('cause') or {};s=(str(c.get('firstError') or c.get('en') or x.get('outcome')))[:230].replace('\n',' ')
            e=allc[(x['stage'],s)];e[0]+=1;e[1]+=x.get('seconds') or 0;e[2].add(o[3:]);e[3]=max(e[3],x['endedMs'])
print(f'\n# Did not pass, last {H:g} h: hours, runs, workers, last, stage, cause')
for (st,s),e in sorted(allc.items(),key=lambda k:-k[1][1]): print(f"{e[1]/3600:.1f} h {e[0]}x {','.join(sorted(e[2]))} last {day(e[3])} {st}: {s}")
