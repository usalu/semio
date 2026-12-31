"""🔗️ Which sources on live import by name what the named file does not export, or name a file that is not there? Reads imports and exports of the TypeScript and MJS files below the given folders (code only, comments taken out, types included, `export *` followed); runs nothing. Writes names-live-lacks.tsv in this folder. A test in the list cannot load.
Usage: python3 -I names-live-lacks.py <folder below the checkout>..."""
import os,re,sys
C=os.path.dirname(os.path.abspath(__file__))+"/";os.chdir("/Users/ueli/Documents/semio");SKIP={"node_modules","target","dist",".git",".cache","🗑️generated","🤖️generated","🎫️tickets"}
def text(p,M={}):
    if p not in M:
        t=open(p,encoding="utf8",errors="replace").read();M[p]=re.sub(r"(?m)^\s*//.*$","",re.sub(r"/\*[\s\S]*?\*/","",t))
    return M[p]
def names(p,M={},deep=0):
    if p in M:return M[p]
    M[p]=set();t=text(p);n=set(re.findall(r"\bexport\s+(?:declare\s+)?(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:const\s+enum|function\*?|class|const|let|var|type|interface|enum|namespace)\s+([A-Za-z_$][\w$]*)",t))
    for d in re.findall(r"\bexport\s+(?:const|let|var)\s*([\{\[][^=]*?[\}\]])\s*=",t):n|=set(re.findall(r"([A-Za-z_$][\w$]*)\s*(?=[,}\]=])",d))
    for a in re.findall(r"\bexport\s+(?:const|let|var)\s+[^;\n]*",t):n|=set(re.findall(r"[,]\s*([A-Za-z_$][\w$]*)\s*=(?![=>])",a))
    for l in re.findall(r"\bexport\s*(?:type\s*)?\{([^}]*)\}",t):n|={x.split(" as ")[-1].replace("type ","").strip() for x in l.split(",") if x.strip()}
    if re.search(r"\bexport\s+default\b",t):n.add("default")
    n|=set(re.findall(r"\bexport\s*\*\s*as\s+(\w+)",t))
    for s in re.findall(r"\bexport\s*(?:type\s*)?\*\s*from\s*[\"']([^\"']+)[\"']",t):
        q=os.path.normpath(os.path.join(os.path.dirname(p),s)) if s.startswith(".") else None
        if q and os.path.isfile(q):n|=names(q)
        else:n.add("*")
    if re.search(r"module\.exports|\bexports\.",t):n.add("*")
    M[p]=n;return n
def esc(s):
    try:return re.sub(r"\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})",lambda k:chr(int(k[1] or k[2],16)),s).encode("utf-16","surrogatepass").decode("utf-16")
    except(ValueError,OverflowError):return s
out=[];n=0
for top in sys.argv[1:]:
    for d,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in SKIP]
        for f in fs:
            if not f.endswith((".ts",".tsx",".mjs",".mts")) or f.endswith(".d.ts"):continue
            p=os.path.join(d,f);n+=1
            for m in re.finditer(r"(?:^|[;\n}])\s*(?:import|export)\s*(type\s+)?([^;\"'`()]*?)\bfrom\s*[\"'](\.{1,2}/[^\"'\n]+)[\"']",text(p)):
                q=os.path.normpath(os.path.join(d,esc(m[3]).split("?")[0]))
                if not os.path.isfile(q):
                    if re.search(r"\.(ts|tsx|mjs|mts|json)$",q):out.append(("no file","",p,q))
                    continue
                if not q.endswith((".ts",".tsx",".mjs",".mts")):continue
                have=names(q) if not(q.endswith(".mjs") and os.path.isfile(q[:-4]+".d.mts") and m[1]) else names(q[:-4]+".d.mts");g=re.search(r"\{([^}]*)\}",m[2])
                for x in (g[1].split(",") if g else []):
                    x=x.strip();ty=bool(m[1]) or x.startswith("type ");x=re.sub(r"^type\s+","",x).split(" as ")[0].strip()
                    if x and x not in have and "*" not in have and not(q.endswith(".mjs") and ty and os.path.isfile(q[:-4]+".d.mts") and x in names(q[:-4]+".d.mts")):out.append(("no type" if ty else "no name",x,p,q))
with open(C+"names-live-lacks.tsv","w",encoding="utf8") as h:
    print("kind","name","importer","target",sep="\t",file=h);[print(*x,sep="\t",file=h) for x in sorted(set(out))]
import collections;print("files read",n,dict(collections.Counter(x[0] for x in set(out))))
