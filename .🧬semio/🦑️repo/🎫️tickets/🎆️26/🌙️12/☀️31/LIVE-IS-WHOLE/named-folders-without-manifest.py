"""🧭️ Names every folder that a Cargo member list or path dependency on live names and that has no Cargo.toml there. Reads only. Usage, from the checkout root: python3 -I named-folders-without-manifest.py"""
import os,re,subprocess
ls=["git","-c","core.quotepath=off","ls-files","-co","--exclude-standard","--","Cargo.toml","🌎️hub/*/Cargo.toml","🌎️hub/Cargo.toml","🧰️framework/*Cargo.toml","✏️s/*Cargo.toml"]
fs=sorted({f for f in subprocess.run(ls,capture_output=True,text=True).stdout.split("\n") if f and os.path.isfile(f)});miss={}
for f in fs:
    t="\n".join(l for l in open(f,encoding="utf8").read().split("\n") if not l.lstrip().startswith("#"));m=re.search(r"^members\s*=\s*\[(.*?)\]",t,re.M|re.S)
    for kind,q in [("member",x) for x in re.findall(r'"([^"]+)"',m.group(1) if m else "")]+[("path",x) for x in re.findall(r'\bpath\s*=\s*"([^"]+)"',t) if not re.search(r"\.(rs|ts)$",x)]:
        x=os.path.normpath(os.path.join(os.path.dirname(f),q))
        if "*" not in q and not os.path.isfile(x+"/Cargo.toml"):miss.setdefault(x,set()).add((kind,f))
print(len(fs),"manifests; folders named without a manifest:",len(miss))
for x,w in sorted(miss.items()):print(x,"<-",sorted(w)[:3])
