import os,re,subprocess,sys
R='/Users/ueli/Documents/semio'
tomls=subprocess.run(['find','🧰️framework','-name','Cargo.toml','-not','-path','*/target/*','-not','-path','*/node_modules/*'],cwd=R,capture_output=True,text=True).stdout.split('\n')
callers=set()
pat=re.compile(r'semio_framework_runtime_language::(render|fallback|report|findings)')
own={}
def sources(entry,seen):
    entry=os.path.normpath(entry)
    if entry in seen or not os.path.isfile(entry): return
    seen.add(entry)
    t=open(entry,encoding='utf-8').read()
    for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]',t): sources(os.path.join(os.path.dirname(entry),m.group(1)),seen)
    for m in re.finditer(r'^\s*(?:pub\s+)?mod\s+(\w+)\s*;',t,re.M):
        for c in (os.path.join(os.path.dirname(entry),m.group(1)+'.rs'),os.path.join(os.path.dirname(entry),m.group(1),'mod.rs')): sources(c,seen)
bad=0
for t in tomls:
    if not t: continue
    p=os.path.join(R,t);d=os.path.dirname(p);txt=open(p,encoding='utf-8').read()
    ents=[os.path.join(d,m) for m in re.findall(r'^path\s*=\s*"([^"]+\.rs)"',txt,re.M)]
    if not ents and os.path.isfile(os.path.join(d,'src/lib.rs')): ents=[os.path.join(d,'src/lib.rs')]
    seen=set()
    for e in ents: sources(e,seen)
    hit=[s for s in seen if pat.search(open(s,encoding='utf-8').read())]
    if hit:
        dep='semio-framework-runtime-language' in txt
        print('ok     ' if dep else 'MISSING',t,len(hit))
        if not dep: bad+=1; [print('    ',h[len(R)+1:][-90:]) for h in hit]
print('missing',bad)
