#!/usr/bin/env python3
"""🧭️ who-reaches.py --to=<part of a path> [--stage=<name>[,<name>...]] [--from=<part>,...] : which files of the repo tool load a file through value imports, static or dynamic, and by which shortest way.

Reads live, with the texts of the stages in place. `import type` and `export type` are left out, as a loader drops them; imports whose names are all `type` too. Without --from it lists the entries the closure law walks and the first files of change-group on each way. Reads only."""
import collections,json,os,re,sys
os.chdir("/Users/ueli/Documents/semio");H=os.path.expanduser("~/.local/share/semio/");O=dict(a[2:].split("=",1) for a in sys.argv[1:] if a.startswith("--") and "=" in a);over={};gone=set()
for s in filter(None,O.get("stage","").split(",")):
    gone|=set(json.load(open(H+s+"/stage.json",encoding="utf8")).get("deletes") or [])
    for b,_,F in os.walk(H+s+"/tree"):
        for f in F:over[os.path.relpath(b+"/"+f,H+s+"/tree")]=b+"/"+f
S=re.compile(r'(?:^|[\n;}])\s*(import|export)\b(?!\s*\()(?!\s+type\b)([^;"\'=()]*?)\bfrom\s*["\'](\.{1,2}/[^"\'\n]+)["\']|\bimport\(\s*["\'](\.{1,2}/[^"\'\n]+)["\']\s*\)|(?:^|[\n;}])\s*import\s*["\'](\.{1,2}/[^"\'\n]+)["\']');memo={}
def text(p):
    if p in gone:return None
    try:return open(over.get(p,p),encoding="utf8").read()
    except (OSError,UnicodeDecodeError):return None
def out(p):
    if p in memo:return memo[p]
    r=[]
    if re.search(r"\.[cm]?[jt]sx?$",p):
        t=text(p)
        if t is not None:
            t=re.sub(r"/\*.*?\*/",lambda m:"\n"*m[0].count("\n"),t,flags=re.S)
            for m in S.finditer(t):
                if m[3] and m[2]:
                    n=re.match(r"\s*\{(.*)\}\s*$",m[2]);
                    if n and n[1].strip() and all(x.strip().startswith("type ") for x in n[1].split(",") if x.strip()):continue
                q=os.path.normpath(os.path.join(os.path.dirname(p),m[3] or m[4] or m[5]));r.append((q,"dynamic" if m[4] else "static"))
    memo[p]=r;return r
def way(a,to,cut=()):
    q=collections.deque([a]);v={a:None}
    while q:
        x=q.popleft()
        if to in x and x!=a:
            w=[]
            while x is not None:w.append(x);x=v[x]
            return w[::-1],len(v)
        for y,_ in out(x):
            if y not in v and y not in cut:v[y]=x;q.append(y)
    return None,len(v)
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/";L=B+"📚️library/";D=L+"🏗️build/";A=L+"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/";sh=lambda p:p.replace(D,"build:").replace(B,"")
E=[D+"🚉️land/👷️remote-worker/🟦️.ts",A+"📦️runtime/🟦️.ts",A+"📜️script.ts",D+"🕸️graph/🕰️generations/🔌️load/🟨️.mjs",D+"🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs",D+"🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts",D+"📸️snapshot/🧊️frozen/📋️used/🟦️.ts"]
if "from" in O:
    E=[]
    for b,d,F in os.walk(B):
        d[:]=[x for x in d if x!="node_modules"]
        E+=[os.path.normpath(b+"/"+f) for f in F if any(k in b+"/"+f for k in O["from"].split(",")) and re.search(r"\.[cm]?[jt]sx?$",f) and "🧪️tests" not in b]
if __name__=="__main__":
    for e in E:
        if text(e) is None:print("ABSENT",sh(e));continue
        w,n=way(e,O["to"]);print(("REACHES " if w else "free    ")+sh(e),"| files",n)
        if w:print("     "+"\n  -> ".join(sh(x) for x in w[1:]))
