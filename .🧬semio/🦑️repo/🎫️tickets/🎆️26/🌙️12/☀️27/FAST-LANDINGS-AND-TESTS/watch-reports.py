"""👁️ Watches the workers' reports after a landing that changes them: says once when a machine of the first look is missing or silent for more than 90 s at two looks in a row, when it is back, when the status itself fails twice, when the scheduler's program changes, and when a blocker names `need.withheld`. Reads only. Usage, from the checkout root: python3 -I watch-reports.py <minutes>"""
import json,os,subprocess as s,sys,time
E={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};end=time.time()+60*float(sys.argv[1])
def ask(*a):
    try:r=s.run(['repo',*a],capture_output=True,text=True,timeout=40,env=E);return json.loads(r.stdout) if r.returncode==0 else None
    except Exception:return None
say=lambda t:print(time.strftime('%H:%M:%S'),t,flush=True)
first=None;bad={};told=set();failed=0;code=None;known=set()
while time.time()<end:
    d=ask('fleet','status','--json','--section=fleet');f=((d or {}).get('sections') or {}).get('fleet')
    if not f or not f.get('machines'):
        failed+=1
        if failed==2:say('FAULT: fleet status gave no machines at two looks')
    else:
        if failed>=2:say('fleet status answers again')
        failed=0;ages={m['origin']:m['ageSeconds'] for m in f['machines']}
        if first is None:first=set(ages);say(f'watching {len(first)} machines, scheduler program {f["treeCode"]}, oldest report {max(ages.values())} s')
        if code not in (None,f['treeCode']):say(f'scheduler program is now {f["treeCode"]}, {len(ages)} machines')
        code=f['treeCode']
        for m in sorted(first|set(ages)):
            silent='missing' if m not in ages else f'silent for {ages[m]} s' if ages[m]>90 else None
            bad[m]=bad.get(m,0)+1 if silent else 0
            if bad[m]==2:say(f'SILENT: {m} {silent}');told.add(m)
            if not silent and m in told:say(f'{m} reports again');told.discard(m)
    b=ask('blocker','list','--json')
    for r in (b or {}).get('blockers',[]):
        if 'need.withheld' in json.dumps(r,ensure_ascii=False) and r['id'] not in known:known.add(r['id']);say(f'BLOCKER need.withheld: {r["id"]} {r.get("status")} {r.get("detail","")[:300]}')
    time.sleep(40)
say(f'end of the watch: {len(first or [])} machines, silent now: {sorted(told) or "none"}')
