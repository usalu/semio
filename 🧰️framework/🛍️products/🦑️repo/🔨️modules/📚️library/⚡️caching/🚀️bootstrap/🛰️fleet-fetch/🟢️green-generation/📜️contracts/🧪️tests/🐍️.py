import hashlib,json,sys

IGNORED={"description","title","examples","$comment"}
DEFINITIONS={"Messages","ArgumentDiagnostics"}
OPAQUE={"const","enum","default"}

def pointer(s): return s.replace("~","~0").replace("/","~1")

def walk(v,path,opaque,names,out):
    if isinstance(v,list):
        out.add(path+"#array")
        for i,r in enumerate(v):
            if isinstance(r,(dict,list)): walk(r,f"{path}/{i}",opaque,False,out)
            else: out.add(f"{path}[{json.dumps(r)}]")
    elif isinstance(v,dict):
        out.add(path+"#object")
        for k,c in v.items():
            if not opaque and not names and k in IGNORED: continue
            if names and path.endswith("/definitions") and k in DEFINITIONS: continue
            walk(c,f"{path}/{pointer(k)}",opaque or (not names and k in OPAQUE),(not opaque and not names and k in("properties","definitions")),out)
    else: out.add(f"{path}={json.dumps(v)}")

def canonical(v): return json.dumps(v,sort_keys=True,separators=(",",":"),ensure_ascii=False)

def facts(d):
    out=set();walk(d,"",False,False,out)
    return sorted(out)

def shape(v):
    if isinstance(v,list): return "array"
    if isinstance(v,dict): return {k:shape(c) for k,c in v.items()}
    if v is None: return "null"
    if isinstance(v,bool): return "boolean"
    if isinstance(v,(int,float)): return "number"
    return "string"

def digest(kind,text):
    d=json.loads(text)
    if kind=="facts": return hashlib.sha256("\n".join(facts(d)).encode()).hexdigest()
    if kind=="capacity-policy": return hashlib.sha256(canonical(shape(d["hostCapacity"])).encode()).hexdigest()
    rows=[]
    for at in d["x-contract"]:
        n=d
        for part in at.split("/")[1:]: n=n[part.replace("~1","/").replace("~0","~")]
        rows.append([at,facts(n)])
    return hashlib.sha256(canonical(rows).encode()).hexdigest()

if __name__=="__main__":
    print(json.dumps([digest(c["kind"],c["left"])==digest(c["kind"],c["right"]) for c in json.loads(sys.argv[2])]))
