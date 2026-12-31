"""🔎️ Checks one finished play site folder without changing it: page manifest (files, sizes, digests, nothing extra), CNAME and .nojekyll, base path, static references, the module catalog, and the limits of GitHub Pages. The grid is published as four hosts (play, map.assets, media.assets, modules.assets), each with its own folder; the module catalog lies in the modules folder. Usage: python3 -I check-site.py <site folder> [play|map|media|modules]; exit 0 only when nothing is found."""
import hashlib,json,os,re,sys,unicodedata
from urllib.parse import unquote
root=os.path.abspath(sys.argv[1]);family=sys.argv[2] if len(sys.argv)>2 else "play";host="play.semio-tech.com" if family=="play" else family+".assets.semio-tech.com";found=[];notes=[]
MANIFEST="🧾️page.json";CATALOG="🧾️catalog.json"
files={}
for base,dirs,names in os.walk(root):
    if base==root and ".git" in dirs:dirs.remove(".git")
    for name in names:
        path=os.path.join(base,name);rel=os.path.relpath(path,root)
        if name==".DS_Store":notes.append(f"{rel}: written by the Finder");continue
        if os.path.islink(path):found.append(f"{rel}: symbolic link");continue
        files[rel]=os.path.getsize(path)
def sha(rel):
    h=hashlib.sha256()
    with open(os.path.join(root,rel),"rb") as f:
        for part in iter(lambda:f.read(1<<20),b""):h.update(part)
    return h.hexdigest()
def compare(label,rows,prefix=""):
    for row in rows:
        rel=prefix+row["path"]
        if rel not in files:found.append(f"{label}: {rel} is missing")
        elif files[rel]!=row["bytes"]:found.append(f"{label}: {rel} has {files[rel]} bytes, named are {row['bytes']}")
        elif sha(rel)!=row["sha256"]:found.append(f"{label}: {rel} has another digest")
if MANIFEST not in files:found.append(f"no {MANIFEST}")
else:
    page=json.load(open(os.path.join(root,MANIFEST),encoding="utf8"))
    if page["mode"]!="release" or page["family"]!=family:found.append(f"manifest is {page['mode']}/{page['family']}")
    compare("manifest",page["files"])
    named={r["path"] for r in page["files"]};now={p.split("/")[1] for p in named if p.startswith("r/")};kept=sorted({f.split("/")[1] for f in files if f.startswith("r/")}-now)
    if len(now)>1:found.append(f"the manifest names {len(now)} releases")
    if len(kept)>1:found.append(f"more than one earlier release is kept: {kept}")
    notes.append(f"release {sorted(now)}, kept beside it {kept}")
    extra=sorted(f for f in set(files)-named-{MANIFEST} if not(f.startswith("r/") and f.split("/")[1] in kept))
    found+=[f"not in the manifest: {rel}" for rel in extra]
    notes.append(f"manifest names {len(page['files'])} files")
if files.get("CNAME") is None or open(os.path.join(root,"CNAME")).read().strip()!=host:found.append("CNAME is not "+host)
if ".nojekyll" not in files:found.append("no .nojekyll")
normal={unicodedata.normalize("NFC",f):f for f in files};lower={}
for f in files:
    if f.lower() in lower:found.append(f"differs only in case: {f} / {lower[f.lower()]}")
    lower[f.lower()]=f
def resolve(source,ref):
    ref=unquote(re.split(r"[?#]",ref)[0])
    if not ref:return
    target=ref.lstrip("/") if ref.startswith("/") else os.path.normpath(os.path.join(os.path.dirname(source),ref))
    if unicodedata.normalize("NFC",target) not in normal:found.append(f"{source}: reference {ref} leads nowhere")
outside=re.compile(r"^(?:[a-z][a-z0-9+.-]*:|//|#)",re.I);refs=0
for f in files:
    low=f.lower()
    if low.endswith((".html",".css",".js",".mjs")):text=open(os.path.join(root,f),encoding="utf8",errors="replace").read()
    else:continue
    if low.endswith(".html"):hits=re.findall(r"""<(?:script|link|img|source)\b[^>]*?\b(?:src|href)=["']([^"']+)["']""",text)
    elif low.endswith(".css"):hits=[h for h in re.findall(r"""url\(\s*["']?([^"')]+)["']?\s*\)""",text)]
    else:hits=re.findall(r"""(?:\bfrom|\bimport)\s*\(?\s*["'](\.{1,2}/[^"'\s]+)["']""",text)+re.findall(r"""new URL\(\s*["'](\.{0,2}/?[^"'\s$]+\.(?:wasm|js|mjs|woff2|json))["']\s*,\s*import\.meta\.url""",text)
    for h in hits:
        if not outside.match(h):refs+=1;resolve(f,h)
catalogs=[f for f in files if os.path.basename(f)==CATALOG];modules=0
for c in catalogs:
    d=json.load(open(os.path.join(root,c),encoding="utf8"))
    for m in d.get("modules",[]):
        modules+=1;compare(f"module {m['pluginId']}",m["files"],os.path.join(os.path.dirname(os.path.dirname(c)),m["route"],m["directory"],""))
if family=="modules" and not catalogs:found.append(f"no module catalog {CATALOG}: no plugin can be loaded from this folder")
big=[(s,f) for f,s in files.items() if s>=100_000_000];total=sum(files.values())
found+=[f"above GitHub's 100 MB: {f} ({s/1e6:.1f} MB)" for s,f in big]
if total>=1_000_000_000:found.append(f"site has {total/1e6:.0f} MB, Pages allows 1,000")
print(f"{root}: {len(files)} files, {total/1e6:.1f} MB, largest {max(files.values(),default=0)/1e6:.1f} MB, {refs} static references, {modules} modules")
for n in notes:print("note:",n)
for f in found[:60]:print("FOUND:",f)
print(f"{len(found)} findings");sys.exit(1 if found else 0)
