#!/usr/bin/env python3
"""🚦️ before-go.py <stage> <HH:MM:SS of the would-promote's start>: the last look before a GO: sum, bases on live, held list, landing hold, and every promoted file on live that is younger than the would-promote. Exit 0 only when nothing speaks against it. Reads only; machines and own texts have programs of their own."""
import hashlib,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");C=L+".🧬semio/🦑️repo/⚡️cache/implementation";n=sys.argv[1].removesuffix("-stage") if hasattr(str,"removesuffix") else sys.argv[1].replace("-stage","")
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;b=json.load(open(S+n+"-stage/stage.json",encoding="utf8"))["bases"];bad=[p for p,h in b.items() if sha(L+p)!=h]
since=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[2],"%Y-%m-%d %H:%M:%S"));young=set()
for x in os.listdir(C):
    c=os.path.join(C,x,"current.json")
    if os.path.isfile(c):
        for r in json.load(open(os.path.join(C,x,json.load(open(c))["digest"]+".json"),encoding="utf8"))["files"]:
            if os.path.isfile(L+r["path"]) and os.path.getmtime(L+r["path"])>since:young.add(r["path"])
held=[l for l in open(T+"/held-stages.txt",encoding="utf8").read().split("\n") if l and l[0]!="#" and l.split()[0].replace("-stage","")==n];h=S+"hold-landings-until"
try:wait=float(open(h).read().split()[0])>time.time()
except (OSError,ValueError,IndexError):wait=False
print(time.strftime("%T"),n,subprocess.run([sys.executable,"-I",T+"/stage-sum.py",n+"-stage"],capture_output=True,text=True).stdout[:16],"| bases",len(b)-len(bad),"of",len(b),"| held:",bool(held),"| hold after fseventsd:",wait,"| promoted files younger than the call:",len(young),*[p[-70:] for p in sorted(young)][:5]);sys.exit(1 if bad or held or wait or young else 0)
