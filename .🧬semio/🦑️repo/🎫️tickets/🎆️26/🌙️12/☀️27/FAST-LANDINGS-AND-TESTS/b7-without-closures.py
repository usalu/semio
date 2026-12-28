"""✂️ Builds check-b7-without-closures-stage: b7 without the graph closures part (six files). Usage: python3 -I b7-without-closures.py"""
import json,os,re,shutil
S=os.path.expanduser('~/.local/share/semio/');A=S+'check-b7-2-rebased-stage/';T=S+'check-b7-without-closures-stage/';assert not os.path.exists(T);C='📏️headroom/🧾️closures/'
shutil.copytree(A,T,copy_function=shutil.copy);d=json.load(open(A+'stage.json'));out=[p for p in d['bases'] if C in p];assert len(out)==6,out
for p in out: os.remove(T+'tree/'+p);d['bases'].pop(p)
d['deletes']=[p for p in d['deletes'] if p not in out];d['id']='check-b7-without-closures-stage';d['title']=(d['title'][:150]+' (without the graph closures part)');json.dump(d,open(T+'stage.json','w'),ensure_ascii=False,indent=2)
R='/Users/ueli/Documents/semio/';missing=[]
for a,_,fs in os.walk(T+'tree'):
    for x in fs:
        if not x.endswith(('.ts','.mjs')): continue
        t=open(a+'/'+x,encoding='utf8').read();here=os.path.relpath(a,T+'tree')
        for s in re.findall(r'(?:from|import)\s*\(?["\'](\.{1,2}/[^"\']+)["\']',t):
            q=os.path.normpath(here+'/'+s)
            if C in q or C in here:
                if not os.path.exists(T+'tree/'+q) and not os.path.exists(R+q): missing.append((here[-40:],s))
print('files',len(d['bases']),'left in tree',sum(len(f) for _,_,f in os.walk(T+'tree')),'deletes',len(d['deletes']),'missing imports of the closures part',missing)
