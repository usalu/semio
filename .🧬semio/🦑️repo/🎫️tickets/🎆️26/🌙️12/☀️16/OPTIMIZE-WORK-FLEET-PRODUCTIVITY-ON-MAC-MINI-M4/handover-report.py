"""📝️ Renders handover-plan.md and handover-clashes.md from the planner result."""
import json,time,subprocess,collections,os
S='/private/tmp/claude-501/s/987926394926/scratchpad/sf/'
R='/Users/ueli/Documents/semio/'
r=json.load(open(S+'plan.json'))
OR=['g1-m03','g1-m21','g1-m10','g1-m17']
T=lambda ms:time.strftime('%m-%d %H:%M:%S',time.localtime(ms/1000)) if ms else '-'
def ticket(p):
    s=p.split('/')
    return s[6] if p.startswith('.🧬semio/🦑️repo/🎫️tickets/') and len(s)>6 else 'source: '+os.path.dirname(p)[-70:]
import re
B='/Users/Shared/semio-store/v1/blobs/'
NAMES=[re.compile(r'\bfn\s+(\w+)'),re.compile(r'\b(?:function|class|interface|type|const|struct|enum)\s+(\w+)'),re.compile(r'\b(?:test|it|describe)\(\s*[\"\'`]([^\"\'`]{3,60})'),re.compile(r'^\s*\"([\w.\-]{3,40})\"\s*:'),re.compile(r'^\s*(?:pub\s+)?(?:async\s+)?(\w+)\s*[=:(]')]
def names(lines):
    out=[]
    for l in lines:
        for rx in NAMES:
            m=rx.search(l)
            if m:
                n=m.group(1)
                if n not in out:out.append(n)
                break
    return out[:4]
def side(a,b):
    out=subprocess.run(['diff',a,b],capture_output=True,text=True).stdout.splitlines()
    add=[l[2:] for l in out if l.startswith('> ')];rem=[l[2:] for l in out if l.startswith('< ')]
    return len(add),len(rem),names(add+rem)
def diffsentence(x):
    if x['path'].endswith('.md') or x['path'].startswith('.🧬semio'):return old(x)
    try:
        bs=x.get('base');bp=B+bs[:2]+'/'+bs if bs else None
        if bp and os.path.exists(bp):
            wa,wr,wn=side(bp,x['loc']);fa,fr,fn=side(bp,R+x['path'])
            return f"worker changed {wa}+/{wr}- lines around {', '.join(wn) or 'data rows'}; fleet ({x['fleet']['writer']}) changed {fa}+/{fr}- lines around {', '.join(fn) or 'data rows'}"
        wa,wr,wn=side(R+x['path'],x['loc'])
        return f"no common base: worker version created it (around {', '.join(wn) or 'data rows'}), fleet already has a different version; they differ by {wa}+/{wr}- lines"
    except Exception:return 'binary or unreadable'
def old(x):
    try:
        out=subprocess.run(['diff',x['loc'],R+x['path']],capture_output=True,text=True).stdout.splitlines()
        a=sum(l.startswith('>') for l in out);d=sum(l.startswith('<') for l in out)
        return f"fleet version has {a} lines the worker lacks and lacks {d} lines of the worker's"
    except Exception:return 'binary or unreadable'
L=['# Handover plan (phase 1, read only)','','Order: g1-m03, g1-m21, g1-m10, g1-m17. Saved copies refreshed at 20:07 with `unpublished-refresh.py`; newest version per path (repo list, whole tree, newer list). Planner: `handover-plan.py`, renderer: `handover-report.py`. Nothing was written to the tree.','',
'## Rules applied','',
'- Excluded until after the install: all of 🧰️framework/🛍️products/🦑️repo (includes 🎛️dashboard) and 🧰️framework/🔨️modules, root files, workspace crate manifests (Cargo.lock), every module root of a crate that `cargo metadata --no-deps` shows as a path dependency (transitively) of those crates, and every TS/MJS file reached by relative imports from non-test install code. A set (same module directory, or same ticket) with any such file is excluded as a whole.',
'- Clash: the live file differs from the worker file and from the newest fleet version before the worker saved it (or no such base exists and a fleet file is present). Clashes are listed even where the path is inside the install.',
'- Ignored: generated files, logs, `.jsonl`, `__pycache__`, the OPTIMIZE ticket summary.md. Files that the fleet deleted. Files whose live sha already equals the worker sha are not repeated.','',
'## Numbers','','| worker | landable sets | landable files | excluded (install) | clashes | already in fleet | fleet-deleted | ignored |','|---|---|---|---|---|---|---|---|']
for o in OR:
    rs=[x for x in r if x['origin']==o];c=collections.Counter(x['verdict'] for x in rs)
    L.append(f"| {o} | {len({x['set'] for x in rs if x['verdict']=='landable'})} | {c['landable']} | {c['excluded-install']} | {c['clash']} | {c['already-in-fleet']} | {c['deleted-by-fleet']} | {c['generated/ignored']+c['copy-missing']} |")
L+=['','## Landable sets','']
for o in OR:
    L.append(f'### {o}');L.append('')
    sets=collections.defaultdict(list)
    for x in r:
        if x['origin']==o and x['verdict']=='landable':sets[x['set']].append(x)
    for s,xs in sets.items():
        L.append(f'- set `{ticket(xs[0]["path"]) if xs[0]["path"].startswith(".🧬semio") else s}` ({len(xs)} files)')
        for x in sorted(xs,key=lambda y:y['path']):L.append(f'  - `{x["path"]}` {x["sha"][:8]} {T(x["mtimeMs"])} {x["state"]}')
    L.append('')
L+=['## Excluded until after the install','']
for o in OR:
    L.append(f'### {o}');L.append('')
    for x in sorted((x for x in r if x['origin']==o and x['verdict']=='excluded-install'),key=lambda y:y['path']):L.append(f'- `{x["path"]}` {x["sha"][:8]} ({x.get("why")})')
    L.append('')
L+=['## Fleet-deleted (not landed)','']
for x in r:
    if x['verdict']=='deleted-by-fleet':L.append(f'- {x["origin"]} `{x["path"]}`')
if os.path.exists('handover-landed.json'):
    lj=json.load(open('handover-landed.json'));L+=['','## Skipped at landing (11)','']+[f"- {k['origin']} `{k['path']}`: {k['reason']}" for k in lj['skipped']]
    L+=['','## Why landable counts moved between plan (33/20/12/28) and landing (30/19/12/27)','','- g1-m03, 3 files, state changed but absent from the live tree, so only the fleet deleted them: `UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS/console-browser.cjs`, `integration.cjs`, `🎫️ticket.json`.','- g1-m21, 1 file, same reason: `SHOOTING-PLUGIN-END-TO-END/wgpu-mounted-raster-recovery.md`.','- g1-m17, 1 file, same reason: `LAYOUT-PLUGIN-END-TO-END/SETTLED-COMPONENT-LOG-ARCHIVE-20261220.md`.','- The first plan counted them landable because it only looked at journal delete events; the rule was corrected before landing.','- g1-m17 clashes 13 to 11: `🔭️remote-operation/📐️policy/🟦️.ts` and `🧬️schema/🔣️.json` (install tree) were re-saved by the worker after the 20:17 refresh on top of the fleet version, so they are no longer clashes but excluded as install files.']
open('handover-plan.md','w',encoding='utf8').write('\n'.join(L)+'\n')
def DELV(x):
    f=x['fleet'];newer=f['time'] and f['time']>x['mtimeMs']
    why='DELETE NEWER, DELIBERATE' if newer else 'EDIT NEWER'
    return why+'. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at '+T(f['time'])[6:]+' because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code.'
CUTS={o:next(x['cutoffMs'] for x in r if x['origin']==o) for o in OR}
C=['# Handover clashes','','**Correction 21:40:** 31 rows earlier listed as fleet deletions were new files that the worker created after its first save; the loader had defaulted them to "changed". They are not deletions and are no longer here. Only 9 real deletions remain (all m03, all removed by the landing run of this ticket, none by anyone else, none by m04 or m01).','','**Rule used (corrected 20:25):** the author base is the last version the worker had applied. The workers stopped following the fleet at their last journal put: '+', '.join(f"{o} {T(CUTS[o])[6:]}" for o in OR)+' (Dec 20, local). A file is a clash if, after that point, any other origin wrote a version that is neither the version in the fleet at that point nor the worker bytes (also if it was written and later reverted, marked transient), if the live file differs from the version the fleet had when the worker saved it, or if the fleet deleted a file the worker kept editing. Clashes inside the install are listed too. No per-path cursor of the workers was available (`heads.json` holds only bucket hashes, `converge.json` only a status), so a worker that lagged before its last put may have more clashes than listed.','','Saved copy = the worker bytes under `/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/`. Times are local (Dec 20). Scope: `install` = inside the install set of the plan.','']
for o in OR:
    C+=[f'## {o}','']
    g=collections.defaultdict(list)
    for x in r:
        if x['origin']==o and x['verdict']=='clash':g[ticket(x['path'])].append(x)
    for t,xs in g.items():
        C+=[f'### {t}','','| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |','|---|---|---|---|---|---|---|']
        for x in sorted(xs,key=lambda y:y['path']):
            f=x['fleet'];fs='DELETED' if f.get('deleted') else (f['sha'][:8]+(' (transient, reverted)' if f.get('transient') else ''))
            sent='the fleet deleted this file after the worker saved it' if f.get('deleted') else diffsentence(x)
            dv=DELV(x) if f.get('deleted') else ''
            C.append(f"| `{x['path']}` | {'install' if x['inside'] else 'other'} | {x['sha'][:8]} / {T(x['mtimeMs'])} | {fs} / {T(f['time'])} / {f['writer']} | `{x['loc'].replace('/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/','')}` | {sent} | {dv} |")
        C.append('')
open('handover-clashes.md','w',encoding='utf8').write('\n'.join(C)+'\n')
print(len(L),len(C))
