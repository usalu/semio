"""🕳️ Names every member and every path dependency in a tracked Cargo.toml of live (or --stage=<folder> over live) that has no manifest: each one keeps its workspace from loading. Reads only. Usage, from the checkout root: python3 -I absent-paths.py [--stage=<folder>]"""
import os as _o,sys as _s
_o.path.isdir("🧰️framework") and _o.path.isfile("Cargo.toml") or _s.exit("start this from the checkout root / bitte aus der Wurzel des Checkouts starten")
import os,re,subprocess,sys
S=next((a[8:].rstrip("/") for a in sys.argv if a.startswith("--stage=")),None);there=lambda p:os.path.isfile(p) or bool(S) and os.path.isfile(f"{S}/tree/{p}")
read=lambda p:open(f"{S}/tree/{p}" if S and os.path.isfile(f"{S}/tree/{p}") else p,encoding="utf8").read()
L=[p for p in subprocess.run(["git","ls-files","-z","--","*Cargo.toml"],capture_output=True,text=True,check=True).stdout.split("\0") if p and not p.startswith(".🧬") and there(p)];n=0
for p in L:
    t=re.sub(r"(?m)^\s*#.*$","",read(p));d=os.path.dirname(p)
    m=re.search(r"(?m)^members\s*=\s*\[(.*?)\]\s*$",t,re.S);want=[("member",x) for x in re.findall(r'"([^"*]+)"',m[1])] if m else []
    want+=[("path",x) for x in re.findall(r'(?m)^[^\[\n#]*\{[^}\n]*\bpath\s*=\s*"([^"]+)"[^}\n]*\}',t)]
    for k,x in want:
        q=os.path.normpath(os.path.join(d,x))
        if x.endswith(".rs"):continue
        if not there(q+"/Cargo.toml"):n+=1;print(k,p,"->",x)
print(len(L),"manifests,",n,"absent")
