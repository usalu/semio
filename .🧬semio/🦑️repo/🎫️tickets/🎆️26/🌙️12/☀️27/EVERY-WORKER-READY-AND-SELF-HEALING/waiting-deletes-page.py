"""📃 The hub's held deletions other than norm and `d/`: per file who wrote it last and when, and which landed stage of the save folder names it for deletion (then it is intended), and whether another live file has the same text now (then it was moved). Writes `waiting-deletes.md`. Usage: waiting-deletes-page.py"""
import collections,glob,hashlib,json,os,time
R='/Users/ueli/Documents/semio/';L=os.path.expanduser('~/.local/share/semio/');last={}
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(f,errors='replace'):
        i=l.find('"path":"')
        if i<0: continue
        try:e=json.loads(l)
        except ValueError: continue
        p=e['path']
        if p.startswith('.git/'): continue
        if e['hlc']>last.get(p,('',))[0]: last[p]=(e['hlc'],e['operation'],e.get('sha256'),e['hlc'].split('-',2)[2])
M=[p for p,(h,o,s,a) in last.items() if o=='put' and not os.path.lexists(R+p) and not p.startswith(('✏️s/🔌️plugins/📕️norm/','🌎️hub/🧩️compositions/📕️norm/','d/'))]
St=collections.defaultdict(list)
for f in glob.glob(L+'*/stage.json'):
    try:j=json.load(open(f))
    except Exception: continue
    for p in j.get('deletes') or []: St[p].append((os.path.getmtime(f),os.path.basename(os.path.dirname(f))))
by=collections.defaultdict(list)
for p,(h,o,s,a) in last.items():
    if o=='put' and s: by[s].append(p)
rows=[]
for p in M:
    h,o,s,a=last[p];mv=[q for q in by[s] if q!=p and os.path.isfile(R+q)];st=sorted(St[p]);rows.append((st[-1][1] if st else 'moved' if mv else 'unknown','/'.join(p.split('/')[:3]) if '🎫️tickets' not in p else 'ticket '+p.split('/')[7] if len(p.split('/'))>7 else 'ticket',p,a,time.strftime('%d.%m. %H:%M',time.localtime(int(h[:13])/1000)),mv[:1]))
G=collections.defaultdict(list);[G[(r[0],r[1])].append(r) for r in rows]
with open('waiting-deletes.md','w') as o:
    o.write(f"# 🗑️ Deletions the hub holds back, without norm and `d/`\n\nMade {time.strftime('%d.%m.%Y %H:%M')} by `waiting-deletes-page.py`; journals reach back to 8 December. The files are gone on the hub and still stand on the other machines. **{len(rows)} files.** \"Intended by\" = the landed stage that names the deletion; \"moved\" = the same text stands under another name on live; \"unknown\" = nobody says so.\n\n| Intended by | Area | Files | Last written by |\n|---|---|---|---|\n")
    for (s,a),v in sorted(G.items(),key=lambda x:(x[0][0]=='unknown',-len(x[1]))): o.write(f"| {s} | {a} | {len(v)} | {', '.join(sorted({r[3] for r in v}))} |\n")
    o.write('\n## The files\n\n');[o.write(f"- `{r[2]}` ({r[0]}; {r[3]} {r[4]}{'; now `'+r[5][0]+'`' if r[5] else ''})\n") for r in sorted(rows)]
print(time.strftime('%T'),len(rows));[print(len(v),*k,v[0][2][-70:]) for k,v in sorted(G.items(),key=lambda x:-len(x[1]))[:24]]
