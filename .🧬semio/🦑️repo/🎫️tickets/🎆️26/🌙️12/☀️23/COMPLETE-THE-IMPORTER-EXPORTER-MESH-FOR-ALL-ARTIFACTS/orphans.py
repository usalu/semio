"""🧩️ Lists Rust files below the import and export folders of the plugins that no `#[path]`, `include!` or Cargo target of the same plugin names, so they are never compiled. Usage: orphans.py [part of a path]"""
import collections,os,re,subprocess,sys
os.chdir(subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip())
part=sys.argv[1] if len(sys.argv)>1 else ""
files=[f for f in subprocess.run(["git","-c","core.quotepath=off","ls-files","-co","--exclude-standard","-z","--","✏️s/🔌️plugins/*.rs","✏️s/🔌️plugins/*Cargo.toml"],capture_output=True,text=True).stdout.split("\0") if f and os.path.exists(f)]
plugin=lambda f:"/".join(f.split("/")[:5]) if "/🗿️artifacts/" in f else "/".join(f.split("/")[:3])
mounts=collections.defaultdict(set);exact=set()
for f in files:
    text=open(f,encoding="utf8",errors="replace").read()
    found=re.findall(r'(?:#\[(?:cfg_attr\([^"\n]*)?path\s*=\s*|include!\(\s*|^\s*path\s*=\s*)"([^"]+\.rs)"',text,re.M)
    for value in found:
        exact.add(os.path.normpath(os.path.join(os.path.dirname(f),value)))
        tail=[x for x in value.split("/") if x not in("..",".")]
        mounts[f.split("/")[2]].add("/".join(tail))
    for name in re.findall(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',text,re.M): exact.add(os.path.join(os.path.dirname(f),name+".rs"));exact.add(os.path.join(os.path.dirname(f),name,"mod.rs"))
orphans=collections.defaultdict(list)
for f in files:
    if not f.endswith(".rs") or "/🚪️io/" not in f or part not in f or f in exact: continue
    if "/📦️packages/" in f: continue
    bits=f.split("/");known=mounts[bits[2]]
    if any("/".join(bits[-n:]) in known for n in range(2,len(bits))): 
        near="/".join(bits[-2:]);folder=os.path.dirname(os.path.dirname(f))
        if near not in known or any(m.startswith(folder.split("/🚪️io")[0]) for m in exact if m.endswith(near) and m==f): continue
        if any(m==f for m in exact): continue
        owners=[g for g in (folder+"/🦀️.rs",) if os.path.exists(g)]
        if not owners or "/".join(bits[-2:]) in open(owners[0],encoding="utf8").read() : continue
    orphans["/".join(bits[2:5])].append("/".join(bits[bits.index("🚪️io"):]))
for artifact,paths in sorted(orphans.items()): print(f"{len(paths):4} {artifact}:",*paths[:3],sep="  ")
print(sum(map(len,orphans.values())),"files without a mount")
