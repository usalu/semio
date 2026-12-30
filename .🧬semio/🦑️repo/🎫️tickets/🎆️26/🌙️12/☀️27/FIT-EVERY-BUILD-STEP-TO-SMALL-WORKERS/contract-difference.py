"""🧾 Which contract file of the checkout differs in behaviour from the one the installed `repo` carries. Reads only; starts nothing."""
import json,os
R=os.path.expanduser("~/Documents/semio/");H=os.path.dirname(os.path.abspath(__file__));D=os.path.expanduser("~/.local/share/semio/repo/")
b=open(D+"g/"+json.load(open(D+"current.json"))["generation"]+"/repo","rb").read();dec=json.JSONDecoder()
P=json.load(open(R+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🤝️compatibility.json"));ig,idf,op=set(P["ignoredKeywords"]),set(P["ignoredDefinitions"]),set(P["opaqueKeywords"])
def walk(v,p="",opaque=False,names=False,out=None):
    out=set() if out is None else out
    if isinstance(v,dict):
        out.add(p+"#object")
        for k,c in v.items():
            if not opaque and not names and k in ig:continue
            if names and p.endswith("/definitions") and k in idf:continue
            walk(c,p+"/"+k.replace("/","~1"),opaque or(not names and k in op),not opaque and not names and k in("properties","definitions"),out)
    elif isinstance(v,list):
        out.add(p+"#array")
        for i,c in enumerate(v):
            if isinstance(c,(dict,list)):walk(c,f"{p}/{i}",opaque,False,out)
            else:out.add(f"{p}[{json.dumps(c,ensure_ascii=False)}]")
    else:out.add(p+"="+json.dumps(v,ensure_ascii=False))
    return out
def embedded(live,text):
    best=None
    for key in('"$id"','"x-contract"','"hostCapacity"','"adapters"','"$schema"'):
        i=text.find(key)
        if i<0:continue
        head=text[:i].encode();probe=text[i:i+90].encode();at=b.find(probe)
        while at>=0:
            for back in range(max(0,at-len(head)-4000),at+1):
                if b[back:back+1]==b"{" and b[back+1:back+3] in(b"\n ",b"\r\n",b'"$',b' "'):
                    try:v,_=dec.raw_decode(b[back:back+4*len(text)+400000].decode("utf8","ignore"))
                    except ValueError:continue
                    if isinstance(v,dict) and len(set(v)&set(live))>=max(1,len(live)//2):return v
            at=b.find(probe,at+1)
    return best
shape=lambda v:"array" if isinstance(v,list) else {k:shape(c) for k,c in v.items()} if isinstance(v,dict) else "null" if v is None else type(v).__name__.replace("float","int")
for p in open(H+"/contract-files.txt",encoding="utf8").read().split("\n")[:-1]:
    raw=open(R+p,"rb").read()
    if raw in b:continue
    text=raw.decode();live=json.loads(text);old=embedded(live,text);print("##",p[-95:])
    if old is None:print("   the program's own copy was not found (projected or compressed)");continue
    if "hostCapacity" in live:a,c=walk(shape(old["hostCapacity"])),walk(shape(live["hostCapacity"]))
    elif "x-contract" in live:
        get=lambda d,q:__import__("functools").reduce(lambda n,k:n.get(k.replace("~1","/").replace("~0","~")) if isinstance(n,dict) else None,q.split("/")[1:],d);a=set();c=set()
        print("   pointers equal:",old.get("x-contract")==live["x-contract"],len(live["x-contract"]))
        for q in live["x-contract"]:a|={q+x for x in walk(get(old,q))};c|={q+x for x in walk(get(live,q))}
    else:a,c=walk(old),walk(live)
    print(f"   only in the program {len(a-c)}, only in live {len(c-a)}")
    for t,s in(("program",a-c),("live   ",c-a)):
        for x in sorted(s)[:14]:print("   ",t,x[:230])
