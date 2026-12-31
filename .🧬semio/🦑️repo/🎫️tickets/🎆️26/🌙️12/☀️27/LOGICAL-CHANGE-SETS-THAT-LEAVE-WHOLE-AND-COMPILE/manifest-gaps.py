"""🧱️ Names every Cargo manifest on live whose workspace member, path dependency or declared target file is not there: one such gap stops the whole workspace. Reads live only, ticket folders and files generated at build (🤖️generated, ignored by git) left out. The manifests come from git's index and from the paths today's journals name. Exit 0 none, 1 some.
Usage: python3 -I manifest-gaps.py"""
import glob,json,os,re,subprocess,sys,time
R="/Users/ueli/Documents/semio/";os.chdir(R);F={x for x in subprocess.run(["git","-c","core.fsmonitor=false","ls-files","-z","--","Cargo.toml","*/Cargo.toml"],capture_output=True,check=True).stdout.decode().split("\0") if x}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f or time.time()-os.path.getmtime(f)>86400:continue
    for l in open(f,encoding="utf8",errors="replace"):
        if 'Cargo.toml"' in l:
            try:F.add(json.loads(l)["path"])
            except(ValueError,KeyError):pass
gaps=[];seen=0
for f in sorted(F):
    if os.path.basename(f)!="Cargo.toml" or f.startswith(".🧬semio/") or "/.cache/" in f or not os.path.isfile(f):continue
    seen+=1;t=re.sub(r"(?m)^\s*#.*$","",open(f,encoding="utf8",errors="replace").read());d=os.path.dirname(f);S=re.split(r"(?m)^\s*\[+([^\[\]\n]+)\]+\s*$",t)
    for h,b in zip([""]+S[1::2],S[::2]):
        h=h.strip()
        if h=="workspace":
            for x in re.findall(r'"([^"]+)"',(re.search(r"(?ms)^\s*members\s*=\s*\[(.*?)\]",b) or ["",""])[1]):
                if not "*" in x and not os.path.isfile(os.path.join(d,x,"Cargo.toml")):gaps.append((f,"member",x))
        elif "dependencies" in h or h.startswith("patch"):
            for x in re.findall(r'\bpath\s*=\s*"([^"]+)"',b):
                if not os.path.isfile(os.path.join(d,x,"Cargo.toml")):gaps.append((f,"dependency",x))
        elif h in("lib","bin","test","bench","example"):
            for x in re.findall(r'(?m)^\s*path\s*=\s*"([^"]+)"',b):
                if "🤖️generated/" not in x and not os.path.isfile(os.path.join(d,x)):gaps.append((f,h,x))
print(time.strftime("%T"),seen,"manifests,",len(gaps),"gaps in",len({g[0] for g in gaps}))
for f,k,x in gaps:print(time.strftime("%d %H:%M",time.localtime(os.path.getmtime(f))),k,"|",f[-110:],"|",x[-110:])
sys.exit(bool(gaps))
