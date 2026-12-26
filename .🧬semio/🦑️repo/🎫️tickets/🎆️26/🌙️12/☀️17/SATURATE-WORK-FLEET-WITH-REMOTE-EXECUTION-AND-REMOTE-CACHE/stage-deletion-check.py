"""🗑️ For stages applied in order over the live tree: every text file that still names a deleted file (by its path tail or, for a file beside it, by its name), and every name or JSON key a written file no longer has that another file still uses. Searches the staged files and the tracked files of the repo product and the process module only.
Usage, from the checkout root: python3 -I <this file> <stage-with-deletes> <stage>..."""
import json,os,re,subprocess,sys
ROOT=os.getcwd()
AREAS=["🧰️framework/🛍️products/🦑️repo","🧰️framework/🔨️modules/🏃️process"]
def read(path):
    if not os.path.exists(path): return None
    with open(path,"rb") as handle: return handle.read().decode("utf-8","replace")
final,deleted={},set()
stages=sys.argv[2:]+[sys.argv[1]]
for stage in stages:
    manifest=json.load(open(stage+"/stage.json",encoding="utf-8"))
    for folder,_,names in os.walk(stage+"/tree"):
        for name in names:
            if name!=".DS_Store": final[os.path.relpath(os.path.join(folder,name),stage+"/tree")]=os.path.join(folder,name)
    for path in manifest.get("deletes",[]):
        deleted.add(path); final.pop(path,None)
def text(path): return read(final[path]) if path in final else read(path)
listed=subprocess.run(["git","ls-files","-z","--",*AREAS],capture_output=True,text=True).stdout.split("\0")
files=sorted((set(filter(None,listed))|{p for p in final})-deleted)
sources=[p for p in files if p.rsplit(".",1)[-1] in ("ts","tsx","mts","mjs","js","json","py","toml","rs","ps1","sh")]
contents={p:text(p) for p in sources}
contents={p:c for p,c in contents.items() if c is not None and len(c)<3_000_000}
print("files searched",len(contents),"deleted",len(deleted))
quoted=re.compile(r"""["'`]([^"'`\n]*)["'`]""")
hits=0
for source,content in contents.items():
    for match in quoted.finditer(content):
        value=match.group(1).split("?")[0]
        if not value or "/" not in value and "." not in value: continue
        folder=os.path.dirname(source)
        anchors=[folder]
        if not value.startswith("."):
            parts=folder.split("/")
            anchors=["/".join(parts[:n]) for n in range(len(parts),-1,-1)]
        hit={os.path.normpath(os.path.join(anchor,value)) for anchor in anchors}&deleted
        for d in hit:
            hits+=1; print("  names deleted:",source.split("📚️library/")[-1],"->",d.split("📚️library/")[-1],"|",value[-90:])
print("references to deleted files",hits)
def below(path):
    staged="%s/tree/%s"%(sys.argv[2],path)
    return read(staged) if os.path.exists(staged) else read(path)
exported=re.compile(r"^export\s+(?:declare\s+)?(?:async\s+)?(?:const|let|var|function\*?|class|type|interface|enum)\s+([\w$]+)",re.M)
def keys(value,prefix=""):
    found=set()
    if isinstance(value,dict):
        for key,item in value.items(): found.add(key); found|=keys(item)
    elif isinstance(value,list):
        for item in value: found|=keys(item)
    return found
lost=json.load(open(os.path.expanduser("~/.local/share/semio/lost-exports-stage/stage.json"),encoding="utf-8"))
for path in sorted(p for p in final if p in lost["bases"]):
    old,new=below(path),read(final[path])
    if old is None: continue
    if path.endswith(".json"): gone=keys(json.loads(old))-keys(json.loads(new))
    else: gone=set(exported.findall(old))-{n for n in exported.findall(new)}-{p.strip().split(" as ")[-1] for m in re.findall(r"export\s*(?:type\s*)?\{([^}]*)\}",new) for p in m.split(",")}
    for name in sorted(gone):
        users=[s.split("📚️library/")[-1] for s,c in contents.items() if s!=path and re.search(r"(?<![\w$-])"+re.escape(name)+r"(?![\w$-])",c)]
        print("  removed from",path.split("📚️library/")[-1],":",name,"| still occurs in",len(users),users[:4])
