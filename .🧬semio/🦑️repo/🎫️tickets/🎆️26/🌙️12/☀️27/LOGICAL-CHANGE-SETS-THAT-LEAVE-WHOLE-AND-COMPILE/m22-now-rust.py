"""🦀️ For the .rs files of the m22-now stages: names a diff newly uses and where each is defined (stage, live, nowhere), and definitions a diff removes that are still used on live. A reading aid, not a compiler. Writes <work>/rust.json; reads only.
Usage: python3 -I m22-now-rust.py <work folder>"""
import collections,difflib,glob,json,os,re,subprocess,sys
W=sys.argv[1].rstrip("/")+"/";L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/"
env={**os.environ,"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}
def code(t):return re.sub(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"',lambda m:'""' if m[0][0]=='"' else "",t,flags=re.S)
DEF=re.compile(r"\b(?:fn|struct|enum|trait|type|mod|union|const|static|macro_rules!)\s+(?:r#)?([A-Za-z_]\w*)")
MEMBER=re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?([A-Za-z_]\w*)\s*(?::(?!:)|\(|\{|,|=\s*\d|$)",re.M)
USED=re.compile(r"\b([A-Za-z_]\w*)\b")
def defs(t):return set(DEF.findall(t))
def members(t):return set(MEMBER.findall(t))
KEY=set("as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn Some None Ok Err Vec String Box Option Result u8 u16 u32 u64 usize i32 i64 f32 f64 bool str".split())
listed=subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off","ls-files","-z","--","*.rs"],cwd=R,capture_output=True,env=env).stdout.decode().split("\0")
paths=set(filter(None,listed))
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('.rs","')
        j=l.find('"path":"')
        if j>=0:
            p=l[j+8:l.find('"',j+8)]
            if p.endswith(".rs"):paths.add(p)
live={}
for p in paths:
    if "🎫️tickets/" in p or "/target/" in p:continue
    try:live[p]=code(open(R+p,encoding="utf8").read())
    except(OSError,UnicodeDecodeError):pass
defined=collections.defaultdict(set);used=collections.defaultdict(set)
for p,t in live.items():
    for n in defs(t)|members(t):defined[n].add(p)
    for n in set(USED.findall(t)):used[n].add(p)
def crate(p):
    d=os.path.dirname(p)
    while d and not os.path.isfile(R+d+"/📦️packages/🦀️rust/Cargo.toml") and not os.path.isfile(R+d+"/Cargo.toml"):d=os.path.dirname(d)
    return d
out={}
for D in sorted(glob.glob(L+"m22-now-*-stage")):
    name=os.path.basename(D)[8:-6];B=json.load(open(D+"/stage.json"))["bases"];new={p:code(open(D+"/tree/"+p,encoding="utf8").read()) for p in B if p.endswith(".rs")}
    if not new:continue
    sdef=collections.defaultdict(set)
    for p,t in new.items():
        for n in defs(t)|members(t):sdef[n].add(p)
    res=out[name]={}
    for p,t in new.items():
        old=live.get(p,"") if B[p] else ""
        add=[l[1:] for l in difflib.unified_diff(old.split("\n"),t.split("\n"),lineterm="",n=0) if l.startswith("+") and not l.startswith("+++")]
        newnames=set(USED.findall("\n".join(add)))-set(USED.findall(old))-KEY
        here=defs(t)|members(t)
        row={"new":B[p] is None,"added":len(add),"removed":sum(1 for l in difflib.unified_diff(old.split("\n"),t.split("\n"),lineterm="",n=0) if l.startswith("-") and not l.startswith("---")),"unfound":[],"elsewhere":{},"gone":{}}
        for n in sorted(newnames):
            if n in here or n[0].isdigit() or len(n)<3:continue
            if n in sdef:continue
            if defined.get(n):
                c=crate(p);near=[x for x in defined[n] if crate(x)==c]
                if not near:row["elsewhere"][n]=sorted(defined[n])[:3]
            else:row["unfound"].append(n)
        for n in sorted(defs(old)-defs(t)):
            if n in sdef:continue
            users=[x for x in used.get(n,()) if x not in new and x!=p and (crate(x)==crate(p) or re.search(r"\bpub\b[^\n;{(]*\b(?:fn|struct|enum|trait|type|mod|const|static)\s+"+n+r"\b",old))]
            if n in set(USED.findall(t)):users.append(p+" (same file, still named)")
            if users:row["gone"][n]=sorted(users)[:4]
        res[p]=row
json.dump(out,open(W+"rust.json","w"),ensure_ascii=False,indent=0)
for name,res in out.items():
    print("==",name,len(res),"rs; added",sum(r["added"] for r in res.values()),"removed",sum(r["removed"] for r in res.values()),"; unfound",sum(len(r["unfound"]) for r in res.values()),"elsewhere",sum(len(r["elsewhere"]) for r in res.values()),"gone",sum(len(r["gone"]) for r in res.values()))
