import pathlib,re,sys
B=next(pathlib.Path("✏️s/🔌️plugins").glob("*wfc/*artifacts/*bitmap"))
def strip(s):
    s=re.sub(r'r(#*)"[\s\S]*?"\1|"(?:\\[\s\S]|[^"\\])*"|//[^\n]*|/\*[\s\S]*?\*/',lambda m:'""' if m[0][0] in 'r"' else '',s); return re.sub(r"'(?:\\.|[^'\\\n])'","''",s)
GATE=re.compile(r'#\[cfg\((?:test|any\(test,\s*feature\s*=\s*"testkit"\)|feature\s*=\s*"testkit"|all\(test[^\]]*)\)\]')
def split(raw):
    """product text, gated text"""
    gated=[]; out=raw
    while True:
        m=GATE.search(out)
        if not m: break
        i=m.end(); depth=0
        while i<len(out):
            c=out[i]
            if c in "([{": depth+=1
            elif c in ")]}":
                depth-=1
                if depth==0 and c=="}": i+=1; break
            elif c==";" and depth==0: i+=1; break
            i+=1
        gated.append(out[m.end():i]); out=out[:m.start()]+out[i:]
    return out,"\n".join(gated)
ITEM=re.compile(r'\b(?:fn|struct|enum|trait|mod|const|static|type)\s+([A-Za-z_]\w*)')
def is_test(p): return any("🧪️" in x or "🧫️" in x for x in p.parts) or "target" in p.parts
def product(root):
    for p in root.rglob("*.rs"):
        if not is_test(p): yield p
def raw_split(p):
    t=p.read_text(errors="ignore")
    # keep gate attributes readable while removing strings and comments
    t=t.replace('feature = "testkit"','feature = __TK__')
    t=strip(t).replace('feature = __TK__','feature = "testkit"')
    return split(t)
roots=[B,pathlib.Path("✏️s/🔌️plugins")/B.parts[2]]
gated_names={}; product_names=set(); texts={}
dirs=[B]+[d for d in pathlib.Path("✏️s/🔌️plugins").glob("*wfc/*") if "artifacts" not in d.name]+[pathlib.Path("🧰️framework")]
for d in dirs:
    for p in product(d):
        t=p.read_text(errors="ignore")
        o,g=raw_split(p) if ("cfg(" in t or B in p.parents) else (t,"")
        if B in p.parents: texts[p]=o
        for n in ITEM.findall(g): gated_names.setdefault(n,str(p))
        product_names.update(ITEM.findall(o))
only={n:w for n,w in gated_names.items() if n not in product_names}
for p,t in texts.items():
    for n in sorted(set(re.findall(r'\b[A-Za-z_]\w*\b',t))&set(only)):
        if re.search(r'(::\s*'+n+r'\b)|(\b'+n+r'\s*(::|\())|(\.'+n+r'\s*\()',t):
            print(str(p.relative_to(B))[-90:],n,"<-",only[n][-90:])
    for m in re.finditer(r'\b(\w*testkit\w*|\w+_laws|semio_framework_test_fixtures|semio_framework_async_macros::async_test)\b',t):
        print("dev?",str(p.relative_to(B))[-90:],m[0])
print("files",len(texts),"gated-only names",len(only))
for c in [*B.rglob("Cargo.toml")]:
    s=c.read_text(); 
    for sec in re.findall(r'\[dev-dependencies\]([\s\S]*?)(?=\n\[|\Z)',s):
        for name in re.findall(r'^([\w-]+)\s*[.=]',sec,re.M):
            normal=any(re.search(r'^'+name+r'\s*[.=]',x,re.M) for x in re.findall(r'\n\[dependencies\]([\s\S]*?)(?=\n\[|\Z)',s))
            if not normal:
                for p,t in texts.items():
                    if re.search(r'\b'+name.replace("-","_")+r'\s*::',t): print("dev-dep used in product",name,str(p.relative_to(B))[-90:])

print("--- names gated inside bitmap and used by bitmap product code")
local={}
for p in product(B):
    o,g=raw_split(p)
    for n in ITEM.findall(g): local.setdefault(n,p)
for p,t in texts.items():
    for n in sorted(local):
        if n in("tests","service_tests") or n.endswith("_tests"): continue
        if re.search(r'(::\s*'+n+r'\b)|(\b'+n+r'\s*(::|\())',t): print(str(p.relative_to(B))[-90:],n)
