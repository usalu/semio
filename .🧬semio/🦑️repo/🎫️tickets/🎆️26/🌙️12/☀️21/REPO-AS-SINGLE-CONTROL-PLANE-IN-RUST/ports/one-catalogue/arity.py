# 🔢️ Lists the commands whose declared operands differ from the arity the hand-written command tree had. Run before the rewrite.
import json,re,sys,pathlib
here=pathlib.Path(__file__).parent
src=pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🌳️command-tree/🦀️.rs").read_text()
d=json.load(open(here/"staged/root.json"))
decl={}
def walk(n,p):
    for x in n:
        q=p+[x["usage"].split()[0]]
        if "effects" in x: decl[" ".join(q)]=x
        walk(x.get("children",[]),q)
walk(d,[])
orig={}
for m in re.finditer(r'(root_command\("([^"]+)"\)|child_command\("([^"]+)",\s*"([^"]+)"\)|single_ticket_command\("([^"]+)"|list_command\("([^"]+)")',src):
    path=m[2] or (m[3]+" "+m[4] if m[3] else "ticket "+m[5] if m[5] else m[6]+" list")
    rest=src[m.end():]
    stmt=rest[:rest.find(".run(") if ".run(" in rest else 0]
    a=re.search(r'\.args\(Arity::(\w+)(?:\(([^)]*)\))?\)',stmt)
    orig[path]=("AtMost","1",False) if m[5] else ("None",None,False) if m[6] else (a[1] if a else "Any", a[2] if a else None, ".raw()" in stmt)
for name,n in decl.items():
    if name not in orig: print("no orig",name); continue
    args=n.get("arguments",[])
    mn=sum(bool(a.get("required")) for a in args); mx=None if any(a.get("variadic") for a in args) else len(args)
    kind,val,raw=orig[name]
    if raw or n.get("raw"):
        if raw!=bool(n.get("raw")): print("raw differs",name)
        continue
    nums=[int(v) for v in (val or "").split(",") if v.strip()]
    lo,hi={"Any":(0,None),"None":(0,0),"Exact":(nums[:1]*2) or (0,0),"AtMost":[0]+nums[:1],"Between":nums or (0,0)}[kind]
    if (lo,hi)!=(mn,mx): print(f"{name}: was {kind}({val}) now {mn}..{mx}")
for name in orig:
    if name not in decl: print("undeclared",name)
