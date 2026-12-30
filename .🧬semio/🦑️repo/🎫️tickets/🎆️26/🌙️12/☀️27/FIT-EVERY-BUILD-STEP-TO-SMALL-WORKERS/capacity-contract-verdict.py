"""⚖️ The installed program's own rule (`compatible_with`) on the capacity schema: does the program accept <file>? Rebuilt from the Rust text, line by line; the program's copy of the schema is read out of the program. usage: capacity-contract-verdict.py [<schema file>]"""
import json,os,sys
R=os.path.expanduser("~/Documents/semio/");D=os.path.expanduser("~/.local/share/semio/repo/");F=R+"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"
P=json.load(open(R+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🤝️compatibility.json"));IG,IDF,OP=map(set,(P["ignoredKeywords"],P["ignoredDefinitions"],P["opaqueKeywords"]));UNDER=P["additiveRequiredUnder"]
live=json.load(open(sys.argv[1] if len(sys.argv)>1 else F));b=open(D+"g/"+json.load(open(D+"current.json"))["generation"]+"/repo","rb").read()
def own():
    key=('"$id": '+json.dumps(live["$id"])).encode();at=b.find(key);dec=json.JSONDecoder()
    while at>=0:
        i=b.rfind(b"{",0,at)
        while i>=0 and at-i<20000:
            try:v,_=dec.raw_decode(b[i:i+3000000].decode("utf8","ignore"))
            except ValueError:v=None
            if isinstance(v,dict) and "definitions" in v:return v
            i=b.rfind(b"{",0,i)
        at=b.find(key,at+1)
    sys.exit("the program's own copy was not found")
esc=lambda k:k.replace("~","~0").replace("/","~1")
def contract(d):
    parts={}
    for q in d["x-contract"]:
        n=d
        for k in q.split("/")[1:]:n=n[k.replace("~1","/").replace("~0","~")]
        parts[q]=n
    return {"parts":parts}
def facts(v):
    f,opt,req=set(),set(),set()
    def walk(v,p,o,names):
        if isinstance(v,dict):
            f.add(p+"#object")
            if not o and not names and isinstance(v.get("properties"),dict):
                r=set(v.get("required") or []) if isinstance(v.get("required"),list) else set()
                for n in v["properties"]:(req if n in r else opt).add(p+"/properties/"+esc(n))
            for k,c in v.items():
                if not o and not names and k in IG:continue
                if names and p.endswith("/definitions") and k in IDF:continue
                walk(c,p+"/"+esc(k),o or(not names and k in OP),not o and not names and k in("properties","definitions"))
        elif isinstance(v,list):
            f.add(p+"#array")
            for i,c in enumerate(v):
                if isinstance(c,(dict,list)):walk(c,f"{p}/{i}",o,False)
                else:f.add(f"{p}[{json.dumps(c,ensure_ascii=False,separators=(',',':'))}]")
        else:f.add(p+"="+json.dumps(v,ensure_ascii=False))
    walk(v,"",False,False);return f,opt,req
delim=lambda x,root:x.startswith(root) and x[len(root):][:1] in("/","=","[","#")
old=own();(k,_,_),(n,opt,req)=facts(contract(old)),facts(contract(live));gone=k-n
new=lambda root:root+"#object" not in k
def allowed(x):
    if any(delim(x,r) and not any(delim(o,r) for o in k) for r in opt):return True
    return any(delim(x,u) for u in UNDER) and any(delim(x,r) and new(r) for r in req)
bad=[x for x in n-k if not allowed(x)]
print("VERDICT:","outdated" if gone or bad else "fits","| gone or changed",len(gone),"| new and not allowed",len(bad),"| new and allowed",len(n-k)-len(bad))
for x in sorted(gone)[:12]:print("  gone:",x[:200])
for x in sorted(bad)[:12]:print("  not allowed:",x[:200])
if len(sys.argv)<2:print("Grant.if, program:",json.dumps(old["definitions"]["Grant"].get("if"))[:300]);print("Grant.if, live:   ",json.dumps(live["definitions"]["Grant"].get("if"))[:300]);print("Grant.then, program:",json.dumps(old["definitions"]["Grant"].get("then"))[:300]);print("Grant.then, live:   ",json.dumps(live["definitions"]["Grant"].get("then"))[:300]);print("formats:",[x["definitions"]["Protocol"]["const"].get("grantFormat") for x in(old,live)])
