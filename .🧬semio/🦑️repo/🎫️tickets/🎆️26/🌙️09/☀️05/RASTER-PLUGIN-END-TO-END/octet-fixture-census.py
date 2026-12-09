import json,os,re,sys
ROOT="/Users/ueli/Documents/semio"
SKIP={"target","node_modules",".cache",".git"}
TICKETS="/.🧬semio/🦑️repo/🎫️tickets/"
ATTR=re.compile(r'#\[value\((.*?)\)\]',re.S)
WITH=re.compile(r'\b(?:serialize_controlled_with|with)\s*=\s*"([^"]+)"')
FIELD=re.compile(r'\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:(?!:)')
OWNER=re.compile(r'\b(struct|enum)\s+([A-Za-z_]\w*)')
def camel(s):
    p=s.split("_");return p[0]+"".join(x[:1].upper()+x[1:] for x in p[1:])
def walk_files(exts):
    for r,d,f in os.walk(ROOT):
        d[:]=[x for x in d if x not in SKIP]
        for n in f:
            if n.endswith(exts): yield os.path.join(r,n)
def rel(p): return p[len(ROOT):]
def rust_fields():
    out=[]
    for fp in walk_files(".rs"):
        try: t=open(fp,encoding="utf-8").read()
        except (OSError,UnicodeDecodeError): continue
        if "bytes" not in t: continue
        for m in ATTR.finditer(t):
            body=m.group(1)
            paths=[w for w in WITH.findall(body) if "bytes" in w.split("::")]
            if not paths: continue
            f=FIELD.match(t,m.end())
            owners=OWNER.findall(t[:m.start()])
            out.append({"file":rel(fp),"line":t.count("\n",0,m.start())+1,
                "field":f.group(1) if f else None,"owner":owners[-1][1] if owners else None,
                "with":paths,"serialize_controlled":"serialize_controlled_with" in body})
    return out
def schema_keys():
    out=[]
    for fp in walk_files(".json"):
        try: j=json.load(open(fp,encoding="utf-8"))
        except (ValueError,OSError): continue
        def w(o):
            if isinstance(o,dict):
                sh=o.get("shape")
                if isinstance(sh,dict) and sh.get("kind")=="bytes64" and isinstance(o.get("key"),str):
                    out.append({"file":rel(fp),"key":o["key"]})
                if o.get("x-semio-shape")=="bytes64": out.append({"file":rel(fp),"key":None})
                for v in o.values(): w(v)
            elif isinstance(o,list):
                for v in o: w(v)
        w(j)
    return out
def octet_array(v):
    return isinstance(v,list) and len(v)>0 and all(type(x) is int and 0<=x<=255 for x in v)
def fixtures(names):
    hits={}
    for fp in walk_files(".json"):
        try: raw=open(fp,encoding="utf-8").read(); j=json.loads(raw)
        except (ValueError,OSError,UnicodeDecodeError): continue
        cnt={}
        def w(o):
            if isinstance(o,dict):
                for k,v in o.items():
                    if octet_array(v) and k in names: cnt[k]=cnt.get(k,0)+1
                    w(v)
            elif isinstance(o,list):
                for v in o: w(v)
        w(j)
        if cnt: hits[rel(fp)]=cnt
    return hits
def pack_semio():
    out=[]
    for fp in walk_files(".semio"):
        if not fp.endswith(".pack.semio"): continue
        b=open(fp,"rb").read()
        out.append({"file":rel(fp),"bytes":len(b),"zip":b[:2]==b"PK","json_like":b[:1] in (b"{",b"["),"head":b[:8].hex()})
    return out
if __name__=="__main__":
    rf=rust_fields(); sk=schema_keys()
    names=set()
    for r in rf:
        if r["field"]:
            names.add(r["field"]); names.add(camel(r["field"]))
    for s in sk:
        if s["key"]: names.add(s["key"]); names.add(camel(s["key"]))
    hits=fixtures(names)
    json.dump({"rust":rf,"schema":sk,"fixtures":hits,"pack":pack_semio()},sys.stdout,ensure_ascii=False,indent=1)
