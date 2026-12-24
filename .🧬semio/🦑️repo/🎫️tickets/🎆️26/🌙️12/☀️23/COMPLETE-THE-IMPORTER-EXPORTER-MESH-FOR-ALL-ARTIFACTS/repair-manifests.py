"""🩹️ Repairs plugin Cargo.toml files after stale overwrites: removes a workspace dependency table that is declared twice with the same path and adds repository crates that a member inherits but its workspace does not list, and removes package entries that a plugin Cargo.lock lists twice. Prints what it cannot repair. Usage: repair-manifests.py"""
import collections,os,re,subprocess
os.chdir(subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip())
check=os.path.join(os.path.dirname(os.path.abspath(__file__)),"duplicate-keys.py")
def findings(): return [line for line in subprocess.run(["python3",check],capture_output=True,text=True).stdout.splitlines() if line.startswith("✏️s/")]
missing=collections.defaultdict(set);double=set()
for line in findings():
    found=re.match(r"(.+?):\d+: (\S+) is not listed in (.+)$",line)
    if found: missing[found[3]].add(found[2])
    else: double.add(line.split(".toml:")[0]+".toml")
for path in double:
    text=open(path,encoding="utf8").read();parts=re.split(r"(?m)^(?=\[)",text);seen={};out=[]
    for part in parts:
        head=re.match(r"\[workspace\.dependencies\.([^\]]+)\]",part);where=re.search(r'(?m)^path\s*=\s*"([^"]+)"',part)
        if head and where:
            if seen.get(head[1])==where[1]: continue
            seen[head[1]]=where[1]
        elif part.startswith("[workspace.dependencies]"):
            for name,value in re.findall(r'(?m)^([\w-]+)\s*=\s*\{[^}\n]*path\s*=\s*"([^"]+)"',part): seen[name]=value
        out.append(part)
    if len(out)<len(parts): open(path,"w",encoding="utf8").write("".join(out));print("removed",len(parts)-len(out),"double tables from",path)
crates={}
for line in subprocess.run(["git","-c","core.quotepath=off","grep","-n","--untracked","-E",'^name = "semio-',"--","✏️s/*Cargo.toml","🧰️framework/*Cargo.toml"],capture_output=True,text=True).stdout.splitlines():
    path,_,name=line.split(":",2);crates[re.search('"(.+)"',name)[1]]=os.path.dirname(path)
for home,names in missing.items():
    known=sorted(name for name in names if name in crates)
    if known:
        text=open(home,encoding="utf8").read().rstrip("\n")+"\n"
        open(home,"w",encoding="utf8").write(text+"".join(f'\n[workspace.dependencies.{name}]\npath = "{os.path.relpath(crates[name],os.path.dirname(home))}"\n' for name in known));print("added",*known,"to",home)
for path in subprocess.run(["git","-c","core.quotepath=off","ls-files","-co","--exclude-standard","-z","--","✏️s/*Cargo.lock"],capture_output=True,text=True).stdout.split("\0"):
    if not path or not os.path.exists(path): continue
    head,*packages=open(path,encoding="utf8").read().split("\n[[package]]\n");seen=set();kept=[]
    for package in packages:
        key=tuple((re.search(rf'(?m)^{field} = "(.+?)"',package) or ["",""])[1] for field in ("name","version","source"))
        if key not in seen: seen.add(key);kept.append(package.rstrip("\n")+"\n")
    if len(kept)<len(packages): open(path,"w",encoding="utf8").write("\n[[package]]\n".join([head,*kept]));print("removed",len(packages)-len(kept),"double packages from",path)
print("left:",*(findings() or ["nothing"]),sep="\n")
