import re,subprocess,sys,os
root="/Users/ueli/Documents/semio"
lst=open(root+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/example-stubs-A.txt").read().split("\n")
def snake(s): return re.sub(r'(?<!^)([A-Z])',r'_\1',s).lower()
def kebab(s): return snake(s).replace("_","-")
bad=0
for p in filter(None,lst):
    full=os.path.join(root,p); t=open(full).read()
    sub=full.split("/✏️editor/")[0]
    blob="";
    for dp,_,fs in os.walk(sub):
        if "/🧪️tests" in dp or "/📚️examples" in dp: continue
        for f in fs:
            if f.endswith(".rs"):
                blob+=open(os.path.join(dp,f),errors="ignore").read()
    head=t.split("\n")[0]
    ok=len(t)>64 and re.match(r"semio [a-z0-9.]+\.cmd v1$",head) and "steps=[" in t and "]\n" in t
    m=re.search(r"steps=\[\n(.*?)\n\]",t,re.S)
    for line in m.group(1).split("\n"):
        toks=re.findall(r'(?:[^\s"]|"[^"]*")+',line.strip())
        act=toks[0]
        if f'"{act}"' not in blob and f'"{kebab(act)}"' not in blob: print("ACTION?",p[:40],act); bad+=1
        for kv in toks[1:]:
            k=kv.split("=")[0]
            if not re.search(r'\b(pub )?'+snake(k)+r'\s*:',blob) and f'"{k}"' not in blob: print("FIELD?",act,k); bad+=1
    print(len(t),"ok" if ok else "BADFMT",p.split("/")[2][:12],p.split("🗿️artifacts/")[1].split("/")[0])
print("issues",bad)
