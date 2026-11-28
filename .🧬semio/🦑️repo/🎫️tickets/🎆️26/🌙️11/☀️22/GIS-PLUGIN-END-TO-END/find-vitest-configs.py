import os,re,json,sys
root=os.getcwd()
skip={"node_modules",".git",".🧬semio","dist","target","🗑️generated","🤖️generated","temp","⚡️cache"}
out={}
for d,ds,fs in os.walk(root):
    ds[:]=[x for x in ds if x not in skip]
    for f in fs:
        if f=="📜️script.ts":
            p=os.path.join(d,f)
            t=open(p,encoding='utf-8',errors='ignore').read()
            if 'runVitest' not in t: continue
            cfgs=sorted(set(re.findall(r'"(\.{1,2}/[^"]*(?:🎚️|vitest|config)[^"]*\.m?[jt]s)"',t)))
            out[os.path.relpath(d,root)]=cfgs
json.dump(out,sys.stdout,ensure_ascii=False,indent=1)
