#!/usr/bin/env python3
"""🎯️ direct-list.py <stage>...: writes `🗑️generated/judge-<stage>.txt`: what must be judged before a stage counts as clean: its TypeScript files, every file that imports one of them directly, and the TypeScript beside a changed JSON file that names it. From the full list the type check itself makes (TYPES7_LIST_ONLY), whose more distant importers only fill it up to 400 and depend on what else is in a joint stage; they stand in `judge-<stage>.wide.txt`."""
import json,os,re,subprocess,sys
G=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");SH=os.path.dirname(os.path.abspath(__file__))+"/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/stage-types-7.sh"
SPEC=re.compile(r'''(?:\bfrom|\bimport|\brequire)\s*\(?\s*["']([^"'\n]+)["']''');CODE=re.compile(r"\.(ts|tsx|mts)$")
from concurrent.futures import ThreadPoolExecutor
wide=lambda s:os.path.isfile(G+"judge-"+s+".wide.txt") or subprocess.run(["zsh",SH,s+"-stage"],env={**os.environ,"TYPES7_LIST_ONLY":G+"judge-"+s+".wide.txt"},check=True,stdout=subprocess.DEVNULL)
with ThreadPoolExecutor(4) as pool:list(pool.map(wide,sys.argv[1:]))
for s in sys.argv[1:]:
    w=G+"judge-"+s+".wide.txt"
    if not os.path.isfile(w):subprocess.run(["zsh",SH,s+"-stage"],env={**os.environ,"TYPES7_LIST_ONLY":w},check=True,stdout=subprocess.DEVNULL)
    b=set(json.load(open(S+s+"-stage/stage.json"))["bases"]);src=lambda f:next((r+f for r in(S+s+"-stage/tree/",L) if os.path.isfile(r+f)),None);out=[]
    for f in (l for l in open(w,encoding="utf8").read().split("\n") if l):
        t=open(src(f),encoding="utf8",errors="replace").read();d=os.path.dirname(f)
        if f in b or any(m.startswith(".") and os.path.normpath(os.path.join(d,m)) in b for m in SPEC.findall(t)) or any(p.endswith(".json") and os.path.basename(p) in t and os.path.dirname(p).startswith(d) for p in b) or any(m.startswith("@semio") for m in SPEC.findall(t)):out.append(f)
    open(G+"judge-"+s+".txt","w",encoding="utf8").write("\n".join(out)+"\n");print(s,len(out),"must be judged, of",sum(1 for _ in open(w,encoding="utf8")),"in the wide list")
