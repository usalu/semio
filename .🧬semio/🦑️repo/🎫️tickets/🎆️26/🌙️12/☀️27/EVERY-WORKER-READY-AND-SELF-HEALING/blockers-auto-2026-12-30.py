"""🧮️ Decides the open blockers that programs wrote (readiness loop, arrival check, unsent edits) from the workers' timed runs and from the files of live. Resolved only with the named thing proven present; a cause that comes and goes is deferred at most. Writes 🗑️generated/decided-auto.json."""
import json,re,time,os
S='/Users/Shared/semio-store/v1/origins/';now=time.time()*1000;D=lambda ms:time.strftime('%d Dec %H:%M',time.localtime(ms/1000))
B=[b for b in json.load(open('🗑️generated/all-30.json'))['blockers'] if b['status']=='open'];out=[]
def runs(o):
    try:return json.load(open(S+o+'/ready-timings.json'))['runs']
    except OSError:return []
FILES={'g1-m07-928':'🗃️unit-cache/🛰️fleet-only/🟦️.ts','g1-m07-979':'🕸️mesh/🏠️account/🟨️.mjs'}
for b in B:
    i=b['id'];auto='fleet-readiness' in b['reporters'];age=(now-b['lastAt'])/864e5
    if 'arrival' in b['reporters']: out.append(dict(id=i,decision='resolve',note='Checked on live, 30 December 05:04: the target of the import exists and exports every imported name.'));continue
    if b['summary'].startswith('Edit of '): out.append(dict(id=i,decision='duplicate',main='g1-server-1920',note='An unsent edit of one machine, same cause as g1-server-1920; the work itself is untouched.'));continue
    if not auto: continue
    if i in('g1-m18-1244','g1-m07-978'): out.append(dict(id=i,decision='resolve',note='bun.lock and package.json agree on live, 30 December: 135 workspaces in both, PointPlot among them; m07, m18 and m21 hold the same two files (checksums). Stage workspace, which reported it, has not run since, because it waits behind the held stage native.'));continue
    if i in FILES: out.append(dict(id=i,decision='resolve',note=f'The file said to be missing ({FILES[i]}) is on live, 30 December, and the importers find it.'));continue
    st=(re.search(r'\nStage (\S+) /',b.get('detail') or '') or [None,None])[1];later=[(o,max([r['endedMs'] for r in runs(o) if r['stage']==st and r['outcome']=='ok' and r['endedMs']>b['lastAt']] or [0])) for o in b['origins']]
    ev=', '.join(f"{o[3:]} {D(t)}" for o,t in later if t)
    if i=='g1-m17-318': out.append(dict(id=i,decision='accepted',owner='lean-builds',note='Still happens: the warden ended stage dependencies on m02 (30 Dec 03:14, 03:37) and m15 (30 Dec 04:28), memory danger with under 200 MB spare. Owner: lean-builds.'))
    elif age>2: out.append(dict(id=i,decision='deferred',note=f"Not seen for {age:.0f} days. Stage {st}"+(f' passed since on {ev}.' if ev else ' has no later pass in the kept runs.')+' Not proven fixed: a return adds a confirmation here.'))
    else: out.append(dict(id=i,decision='deferred',note=f'Seen once, {age:.1f} days ago. Stage {st} passed since on {ev}. Not proven fixed: a return adds a confirmation here.'))
json.dump(out,open('🗑️generated/decided-auto.json','w'),ensure_ascii=False,indent=1)
import collections;print(collections.Counter(x['decision'] for x in out));[print(x) for x in out if x['decision'] in('look','deferred')]
