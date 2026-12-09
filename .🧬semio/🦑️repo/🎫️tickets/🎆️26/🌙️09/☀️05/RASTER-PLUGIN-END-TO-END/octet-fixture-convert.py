import base64,json,os,sys
R="/Users/ueli/Documents/semio/"
P=R+"✏️s/🔌️plugins/"
S=P+"🗄️stdio/🗿️artifacts/"
SEMIO=S+"🧿️semio/🏅️standards/🔖️v1/🪆️subsets/"
def has(*names): return lambda o:all(n in o for n in names)
ANY=lambda o:True
RULES=[
(P+"🖨️raster",{"rgba8":ANY,"icc":ANY,"samples":has("width","height") if False else ANY}),
(SEMIO+"🖼️image",{"rgba8":ANY,"icc":ANY}),
(SEMIO+"✉️base",{"rgba8":ANY,"icc":ANY}),
(S+"📸️jpg",{"pixels":has("otherSegments"),"rgbData":has("width","height"),"data":has("marker")}),
(S+"📖️pdf",{"packed":has("bits"),"globals":has("kind"),"data":lambda o:"fileName" in o or {"dict","filters","kind"}<=set(o)}),
(P+"🀄️wfc",{"pixels":ANY}),
(P+"💠️lowpoly",{"pixels":ANY}),
(R+"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group",{"recoveryPack":ANY,"recovery_pack":ANY}),
]
SKIP={"target","node_modules",".cache"}
def files():
    for root,_ in RULES:
        for r,d,f in os.walk(root):
            d[:]=[x for x in d if x not in SKIP]
            for n in f:
                if n.endswith(".json"): yield os.path.join(r,n)
def rules_for(fp): return [keys for root,keys in RULES if fp.startswith(root)]
def octets(v): return isinstance(v,list) and all(isinstance(x,int) and not isinstance(x,bool) and 0<=x<256 for x in v)
def convert(forward):
    n=0;seen=set()
    for fp in files():
        if fp in seen: continue
        seen.add(fp)
        raw=open(fp,encoding="utf-8").read()
        try: j=json.loads(raw)
        except ValueError: continue
        keysets=rules_for(fp);hit=[0]
        def walk(o):
            if isinstance(o,dict):
                for k,v in list(o.items()):
                    ok=any(k in ks and ks[k](o) for ks in keysets)
                    if ok and forward and octets(v): o[k]=base64.b64encode(bytes(v)).decode(); hit[0]+=1
                    elif ok and not forward and isinstance(v,str): o[k]=list(base64.b64decode(v,validate=True)); hit[0]+=1
                    else: walk(v)
            elif isinstance(o,list):
                for v in o: walk(v)
        walk(j)
        if not hit[0]: continue
        compact="\n" not in raw.rstrip("\n")
        out=json.dumps(j,separators=(",",":"),ensure_ascii=False) if compact else json.dumps(j,indent=2,ensure_ascii=False)
        open(fp,"w",encoding="utf-8").write(out+("\n" if raw.endswith("\n") else "")); n+=1; print(fp[len(R):])
    print("converted",n,"files")
if __name__=="__main__":
    convert(sys.argv[1]=="forward")
