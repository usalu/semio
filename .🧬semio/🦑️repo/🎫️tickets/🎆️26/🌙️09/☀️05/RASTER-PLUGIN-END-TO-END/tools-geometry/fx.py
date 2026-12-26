import os,re,json,sys
root="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster"
def snaps(v):
    n=0
    if isinstance(v,dict):
        if isinstance(v.get("layers"),list) and ("schema" in v and "id" in v): n+= 0 if "canvas" in v else 1
        for x in v.values(): n+=snaps(x)
    elif isinstance(v,list):
        for x in v: n+=snaps(x)
    return n
for r,d,fs in os.walk(root):
    d[:]=[x for x in d if x not in("node_modules","target","dist")]
    for f in fs:
        if not (f.endswith(".json")): continue
        p=os.path.join(r,f); s=open(p,encoding="utf-8").read()
        if '"layers"' not in s: continue
        try: v=json.loads(s)
        except Exception as e: print("BAD",p,e); continue
        n=snaps(v)
        rel=p.split("✳️any/")[-1]
        if not n:
            print("SKIP(no snapshot)",rel); continue
        ms=list(re.finditer(r'"layers"\s*:\s*\[',s))
        if len(ms)!=n: print("MANUAL",rel,n,len(ms)); continue
        for m in reversed(ms):
            line=s.rfind("\n",0,m.start())+1
            lead=s[line:m.start()]
            spaced=": " in m.group(0)
            c='"canvas": { "x": -256.0, "y": -256.0, "width": 512, "height": 512 }' if spaced else '"canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512}'
            sep=",\n"+lead if lead.strip()=="" else (", " if spaced else ",")
            s=s[:m.start()]+c+sep+s[m.start():]
        json.loads(s); open(p,"w",encoding="utf-8").write(s); print("ok",n,rel)
