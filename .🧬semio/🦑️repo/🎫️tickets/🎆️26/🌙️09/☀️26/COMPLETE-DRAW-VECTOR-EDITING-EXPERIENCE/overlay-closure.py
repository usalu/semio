"""🧅️ Lists the framework Rust files that must go back to an older cut so that one half-changed feature disappears: the seed files, then every file
changed since the cut that uses a public name which the files already listed define only now. Usage: <cut> <seed>..."""
import os,re,sys
cut,seeds=sys.argv[1],sys.argv[2:]
read=lambda p:open(p,encoding="utf-8",errors="replace").read() if os.path.isfile(p) else None
items=re.compile(r'\bpub(?:\([^)]*\))?\s+(?:async\s+|const\s+|unsafe\s+)*(?:struct|enum|trait|type|fn|const|static|mod)\s+([A-Za-z_]\w*)')
exports=re.compile(r'\bpub\s+use\s+([^;]+);')
def names(text):
    found=set(items.findall(text or ""))
    for tree in exports.findall(text or ""): found|=set(re.findall(r'\b([A-Za-z_]\w*)\b(?!\s*::)',tree))
    return found
changed={}
for root in("🧰️framework","🌎️hub"):
    for base,dirs,files in os.walk(root):
        dirs[:]=[d for d in dirs if d not in("node_modules","target",".cache","🧪️tests")]
        for f in files:
            if f.endswith(".rs"):
                p=os.path.join(base,f); now=read(p)
                if now!=read(os.path.join(cut,p)): changed[p]=now
chosen={p for p in seeds}
while True:
    older=set().union(*(names(read(os.path.join(cut,p))) for p in chosen))
    new=set().union(*(names(read(p)) for p in chosen))-older
    add={p for p,text in changed.items() if p not in chosen and any(re.search(r'\b%s\b'%n,text) for n in new if len(n)>5 and n[0].isupper() or "_" in n and len(n)>9 and re.search(r'\b%s\b'%n,text))}
    if not add: break
    chosen|=add
    if len(chosen)>150: break
print("changed",len(changed),file=sys.stderr)
for p in sorted(chosen): print(("new " if not os.path.isfile(os.path.join(cut,p)) else "old ")+p)
