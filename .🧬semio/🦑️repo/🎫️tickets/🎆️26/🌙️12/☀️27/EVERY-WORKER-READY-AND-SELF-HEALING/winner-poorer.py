"""🩹️ Of the D entries: does the version that won and stands on live name something that is not there, and did the own text not? Reads only: Rust `#[path]`, `include*!` and plain `mod x;`, TypeScript relative imports (file there; each named import is exported or re-exported by it), JSON and TOML that do not parse. A finding says "names what is not there", not "does not compile". Usage: winner-poorer.py <possibly-lost.tsv> <out.tsv>"""
import json,os,re,sys
try:import tomllib
except ImportError:tomllib=None
A=[os.path.abspath(a) for a in sys.argv[1:]];os.chdir("/Users/ueli/Documents/semio");L=os.path.expanduser("~/.local/share/semio/set-aside-secured/");rd=lambda p:open(p,encoding="utf8",errors="replace").read() if os.path.isfile(p) else None
strip=lambda t:re.sub(r"/\*.*?\*/","",re.sub(r"(?m)^\s*//.*$","",t),flags=re.S);memo={}
def exports(p,deep=0):
    if p in memo:return memo[p]
    memo[p]=(set(),True);t=rd(p)
    if t is None:return set(),False
    t=strip(t);s=set(re.findall(r"export\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|class|const|let|var|type|interface|enum|namespace)\s+([\w$]+)",t));full=True
    for b in re.findall(r"export\s*(?:type\s*)?\{([^}]*)\}",t):s|={x.split(" as ")[-1].replace("type ","").strip() for x in b.split(",") if x.strip()}
    for m in re.findall(r"export\s+(?:const|let|var)\s*[\{\[]([^=]*)[\}\]]\s*=",t):s|={x.split(":")[-1].strip() for x in m.split(",")}
    if re.search(r"export\s+(?:const|let)\s+[\w$]+[^;\n]*,\s*[\w$]+\s*=",t):full=False
    for f in re.findall(r"export\s*\*\s*from\s*[\"']([^\"']+)",t):
        if not f.startswith(".") or deep>6:full=False;continue
        e,g=exports(os.path.normpath(os.path.join(os.path.dirname(p),f)),deep+1);s|=e;full&=g
    memo[p]=(s,full);return memo[p]
def faults(p,t):
    d=os.path.dirname(p);f=[];e=os.path.splitext(p)[1]
    if e==".json":
        try:json.loads(t)
        except ValueError as x:f.append("JSON: "+str(x)[:60])
    elif e==".toml" and tomllib:
        try:tomllib.loads(t)
        except Exception as x:f.append("TOML: "+str(x)[:60])
    elif e==".rs":
        for q in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',strip(t))+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',strip(t)):
            if not os.path.exists(os.path.normpath(os.path.join(d,q))):f.append("file "+q[-70:])
    elif e in(".ts",".tsx",".mjs",".cts"):
        for n,q in re.findall(r"(?:import|export)\s*(?:type\s*)?([^;\"']*?)\s*from\s*[\"'](\.[^\"']+)[\"']",strip(t)):
            x=os.path.normpath(os.path.join(d,q.split("?")[0]));c=[x]+[x+s for s in(".ts",".tsx",".mts",".mjs",".js",".d.mts","/index.ts")]
            h=next((y for y in c if os.path.isfile(y)),None)
            if h is None:f.append("file "+q[-70:]);continue
            b=re.search(r"\{([^}]*)\}",n)
            if b and h.endswith((".ts",".tsx")):
                s,full=exports(h)
                if full:f+=["name "+k for k in(z.split(" as ")[0].replace("type ","").strip() for z in b[1].split(",")) if k and k!="default" and k not in s]
    return set(f)
R=[l.rstrip("\n").split("\t") for l in open(A[0],encoding="utf8")][1:];o=[];n=0
for r in R:
    if r[0] not in("D","D file gone"):continue
    n+=1;live=rd(r[8]);own=rd(L+r[1]+"/"+r[4])
    if live is None:o.append([r[1],r[2],r[3],"live has no such file",r[6],r[4],r[8]]);continue
    a,b=faults(r[8],live),faults(r[8],own)
    if a:o.append([r[1],r[2],r[3],("own text has it right: " if a-b else "own text has the same: ")+"; ".join(sorted(a)[:4]),r[6],r[4],r[8]])
o.sort(key=lambda x:(not x[3].startswith("own text has it right"),x[3].startswith("live has no"),-int(x[1])));open(A[1],"w",encoding="utf8").write("mac\tlines nowhere\tset aside\tfinding\tversion of\tsum\tpath\n"+"".join("\t".join(x)+"\n" for x in o));print("looked at",n,"findings",len(o))
for x in o:print(x[0],x[1],x[2][5:16],x[4],"|",x[3][:170],"|",x[6][-90:])
