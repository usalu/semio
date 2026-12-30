import json,hashlib,os,shutil,difflib,collections
T=os.path.dirname(os.path.abspath(__file__))
def h(p): return hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
A=f"{T}/STAGE-ALL"; shutil.rmtree(A,ignore_errors=True)
final={}
for s in "SIGNING OPTIMISE UI SAVE LARGE FRAMEWORK".split():
    d=f"{T}/STAGE-{s}/tree"
    for r,_,fs in os.walk(d):
        for f in fs:
            rel=os.path.relpath(os.path.join(r,f),d); final.setdefault(rel,[]).append(s)
def lines(p): return open(p,encoding='utf-8').read().split('\n') if os.path.exists(p) else []
for rel,ss in final.items():
    if 'UI' in ss and len(ss)>1:
        ui=collections.Counter(l.strip() for l in lines(f"{T}/STAGE-UI/tree/{rel}"))
        for s in ss:
            if s=='UI': continue
            added=[l[1:].strip() for l in difflib.unified_diff(lines(rel),lines(f"{T}/STAGE-{s}/tree/{rel}"),lineterm='',n=0) if l.startswith('+') and not l.startswith('+++')]
            missing=[l for l in added if l and l not in ui]
            if missing: print(s,rel.split('🧱️base/')[-1],len(missing),"of",len(added),"added lines not verbatim in UI:",*[m[:220] for m in missing],sep='\n   ')
    elif len(ss)>1: print("CONFLICT without UI",rel,ss)
bases={}
for rel,ss in final.items():
    src=f"{T}/STAGE-{'UI' if 'UI' in ss else ss[-1]}/tree/{rel}"
    os.makedirs(os.path.dirname(f"{A}/tree/{rel}"),exist_ok=True); shutil.copyfile(src,f"{A}/tree/{rel}")
    bases[rel]=h(rel)
    if bases[rel]:
        os.makedirs(f"{A}/base/{os.path.dirname(rel)}",exist_ok=True)
json.dump({"version":1,"id":"STAGE-ALL","lane":"agent","title":"","bases":bases,"deletes":[]},open(f"{A}/stage.json","w"),indent=1,ensure_ascii=False)
for rel,b in bases.items():
    if b: shutil.copyfile(rel,f"{A}/base/{b}")
print(len(bases),"files")
