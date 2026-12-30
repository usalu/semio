"""🪢️ Which stages of one machine belong together: names that a stage adds or takes away (exports, functions, types, fields over 11 letters, new file names) and that other unsent texts of the machine outside the stage carry too, but live does not. Reads saved texts and live only. Usage: python3 -I area-ties.py <m22> <stage prefix, m22-work-> [least shared names=1]"""
import collections,glob,json,os,re,sqlite3,sys,zlib
m,pre=sys.argv[1:3];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";W=re.compile(r"[A-Za-z_][A-Za-z0-9_]{11,}");SRC=(".ts",".tsx",".mjs",".rs",".proto",".graphql",".json",".sql");d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True);S={};own={}
for f in sorted(glob.glob(L+pre+"*-stage/stage.json")):
    n=os.path.basename(os.path.dirname(f))
    if "CHECK" not in n:
        for p in json.load(open(f))["bases"]:own[p]=n[len(pre):-6]
state={x["path"]:x["state"] for x in json.load(open(L+(m+"-all-sorted.json" if os.path.exists(L+m+"-all-sorted.json") else m+"-sorted.json")))};new=collections.defaultdict(set)
for p,z in d.execute("select path,z from files f join texts t on t.sha256=f.sha256"):
    if "🎫️tickets/" in p or not p.endswith(SRC) or state.get(p) in("on-live","fleet-had-it","contained","ignored","removed-since"):continue
    t=zlib.decompress(z).decode("utf8","replace");live=open(R+p,encoding="utf8",errors="replace").read() if os.path.isfile(R+p) else "";fresh=set(W.findall(t))-set(W.findall(live))
    for w in fresh:new[w].add(p)
common=set();cand={w for w,P in new.items() if 1<len(P)}
import subprocess
if cand:
    r=subprocess.run(["rg","-o","-N","-I","--no-filename","-w","-F","-f","-","🧰️framework","✏️s","🌎️hub","🏢️semio-tech"],cwd=R,input="\n".join(cand),capture_output=True,text=True);common=set(r.stdout.split("\n"))
T=collections.defaultdict(lambda:collections.defaultdict(set))
for w in cand-common:
    A={own.get(p,"(in no area)") for p in new[w]}
    for a in A:
        for b in A:
            if a!=b:T[a][b].add(w)
least=int(sys.argv[3]) if len(sys.argv)>3 else 1
for a in sorted(set(own.values())):
    x={b:v for b,v in T[a].items() if len(v)>=least};print(a.ljust(13),sum(v==a for v in own.values()),"files |","ALONE" if not x else "; ".join(f"{b} {len(v)} ({', '.join(sorted(v)[:2])})" for b,v in sorted(x.items(),key=lambda k:-len(k[1]))[:5]))
