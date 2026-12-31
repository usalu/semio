"""🧮️ Turns the evening's proposal into the plan for blockers-batch-30.ts, with the coordinator's corrections. Usage: blockers-evening-2026-12-30.py"""
import json,re
T='/Users/ueli/.claude/projects/-Users-ueli-Documents-semio/378abad0-989c-43ee-b87f-dbfbefc129a9/tool-results/toolu_01LqHtcCsTPrbqBrCDJsSCUa.txt'
seen={};b={}
for l in open(T):
    m=re.match(r'    (id|lastAt): (\S+)',l)
    if l.startswith('  -'):b={}
    if m:b[m[1]]=m[2]
    if len(b)==2:seen[b['id']]=int(b['lastAt'])
fix={'g1-m18-1329':dict(decision='leave'),'g1-server-3807':dict(decision='accepted',priority='p1',owner='lean-builds',note='The snapshot inventory waits for a helper that never settles and keeps the base lock; its own cause, not that of capacity run.'),'g1-server-3799':dict(decision='duplicate',duplicate_of='g1-server-1920',note='An unsent edit of one machine, same cause as g1-server-1920; the work itself is untouched.'),
'g1-server-3805':dict(owner='fast-landings'),'g1-m21-774':dict(owner='fast-landings'),'g1-m21-756':dict(owner='fast-landings'),'g1-m07-990':dict(owner='lean-builds'),'g1-server-3802':dict(note='Checked on live, 30 December 18:25: the kernel entry imports file-open-import, and that file exists. Not compiled.')}
plan=[]
for l in open('🗑️generated/blockers-proposal-evening.jsonl'):
    d=json.loads(l);d.update(fix.get(d['id'],{}))
    if d['decision']=='leave':continue
    r=dict(id=d['id'],decision={'gone':'resolve'}.get(d['decision'],d['decision']),note=d['note'],seen=seen[d['id']])
    if r['decision']=='duplicate':r['main']=d['duplicate_of']
    if r['decision']=='accepted':r['priority']=d['priority'];r['note']+=' Owner: '+d['owner']+'.'
    plan.append(r)
json.dump(plan,open('🗑️generated/blockers-plan-evening.json','w'),ensure_ascii=False,indent=1);print(len(seen),len(plan))
