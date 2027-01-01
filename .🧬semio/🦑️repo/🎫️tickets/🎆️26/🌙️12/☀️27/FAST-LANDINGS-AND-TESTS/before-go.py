#!/usr/bin/env python3
"""🚦️ before-go.py <stage> <HH:MM:SS of the would-promote's start> [<stage that was judged with it and landed since>...]: the last look before a GO: sum, bases on live, held list, landing hold, and every promoted file on live that is younger than the would-promote. It also names every program of the stage that imports a NAME from a JSON file: the loader of the promoted tool gives only `default` there, the checkout gives both, so no test shows it (`repo land change`, 1 January, 00:48). For a stage that changes a packed file it then really runs `repo land` and `repo stage` from the packed tool (commands-answer.py). What cannot be read (the hold, the sum, the packed tools) speaks against it. A promoted file somebody else changed since the would-promote passes only when the stage names it in `"promotedChangeRead"`, path to the sum of the text that was read; another text stops again. Exit 0 only when nothing does. Reads only; machines and own texts have programs of their own."""
import hashlib,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");C=L+".🧬semio/🦑️repo/⚡️cache/implementation";n=sys.argv[1].removesuffix("-stage") if hasattr(str,"removesuffix") else sys.argv[1].replace("-stage","")
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;b=json.load(open(S+n+"-stage/stage.json",encoding="utf8"))["bases"];bad=[p for p,h in b.items() if sha(L+p)!=h]
since=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[2],"%Y-%m-%d %H:%M:%S"));since-=86400*(since>time.time());young=set();packed=set()
for x in os.listdir(C):
    c=os.path.join(C,x,"current.json")
    if os.path.isfile(c):
        for r in json.load(open(os.path.join(C,x,json.load(open(c))["digest"]+".json"),encoding="utf8"))["files"]:
            packed.add(r["path"])
            if os.path.isfile(L+r["path"]) and os.path.getmtime(L+r["path"])>since:young.add(r["path"])
young-={p for x in sys.argv[3:] for p in json.load(open(S+x+"/stage.json",encoding="utf8"))["bases"] if sha(L+p)==sha(S+x+"/tree/"+p)}
read_=json.load(open(S+n+"-stage/stage.json",encoding="utf8")).get("promotedChangeRead") or {};seen={p for p in young if len(str(read_.get(p,"")))>=12 and (sha(L+p) or "").startswith(read_[p])};young-=seen
if seen:print("promoted files that changed on live since the would-promote, read and named with their sums:",*[p[-60:] for p in sorted(seen)])
NAMED=re.compile(r'(?:import|export)\s*\{(?!\s*default\b[^,}]*\})[^}]*\}\s*from\s*["\'][^"\']+\.json["\']');json_=[p for p in b if re.search(r'\.[cm]?tsx?$',p) and '🧪️tests' not in p and os.path.isfile(S+n+'-stage/tree/'+p) and NAMED.search(open(S+n+'-stage/tree/'+p,encoding='utf8').read())]
held=subprocess.run([sys.executable,"-I",T+"/held.py",n+"-stage"]).returncode!=0;h=S+"hold-landings-until"
try:wait=float(open(h).read().split()[0])>time.time()
except FileNotFoundError:wait=False
except (OSError,ValueError,IndexError):wait=True
total=subprocess.run([sys.executable,"-I",T+"/stage-sum.py",n+"-stage"],capture_output=True,text=True).stdout.split();blind=[w for w,x in(("no sum",not total or len(total[0])!=64),("no bases",not b),("no packed tool found",not packed)) if x]
print(time.strftime("%T"),n,total[0] if total else "NO SUM","| NOT KNOWN: "+", ".join(blind) if blind else "| nothing unknown","| bases",len(b)-len(bad),"of",len(b),"| held:",bool(held),"| hold after fseventsd:",wait,"| promoted files younger than the call:",len(young) if packed&set(b) else "0 (none of the stage is promoted; on live "+str(len(young))+")",*[p[-70:] for p in sorted(young)][:5],"| names imported from JSON:",len(json_),*[p[-60:] for p in json_][:3]);answer=subprocess.run([sys.executable,"-I",T+"/commands-answer.py",",".join([n+"-stage",*sys.argv[3:]])]).returncode if packed&set(b) else 0;print("commands from the packed tool:","not concerned" if not packed&set(b) else ["both answer","A COMMAND DOES NOT WORK","NOT JUDGED"][min(answer,2)]);sys.exit(1 if bad or held or wait or (young and packed&set(b)) or json_ or answer or blind else 0)
