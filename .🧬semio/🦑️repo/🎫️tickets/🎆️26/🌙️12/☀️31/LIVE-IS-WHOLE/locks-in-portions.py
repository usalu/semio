"""🔐️ Splits the stage relock.py made into portions of 40: workspaces of play and of name-sharing tools first, only locks Cargo accepted, only bases that still are live's. Writes each stage locks-portion-<n>-stage and its papers with Cargo's answer for each file. Usage, from the checkout root: python3 -I locks-in-portions.py <stage folder> <relock log> <first number> [--dry-run]"""
import hashlib,json,os,re,shutil,sys,time
A,log,first=sys.argv[1].rstrip("/")+"/",sys.argv[2],int(sys.argv[3]);dry="--dry-run" in sys.argv;D=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/")
B=json.load(open(A+"stage.json"))["bases"];sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest();say={}
for l in open(log):
    g=re.match(r"judged \d+/\d+ (\S+) \[([^;\]]+)[^\]]*\] (.+)",l)
    if g:say[g[3].strip()]=(g[1],g[2])
answer=lambda p:say.get(os.path.dirname(p),("none",""))
PLAY=re.compile(r"^🌎️hub/|/🧩️extensions/|/🏭️bridge/")
moved=[p for p in B if sha(p)!=B[p]];doubt=[p for p in B if answer(p)[0]!="fits"];good=sorted((p for p in B if p not in moved and p not in doubt),key=lambda p:(not PLAY.search(p),p))
print(len(B),"locks,",len(good),"good; moved on live since:",moved,"; without a yes of Cargo:",doubt)
for i in range(0,0 if dry else len(good),40):
    n=first+i//40;N=S+f"locks-portion-{n}-stage/";assert not os.path.exists(N);part=good[i:i+40];w="| Lock | Lines more | Cargo's answer to the new text |\n|---|---|---|\n"
    for p in part:
        q=N+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copyfile(A+"tree/"+p,q);w+=f"| `{p}` | {open(q).read().count(chr(10))-open(p).read().count(chr(10))} | {answer(p)[0]} ({answer(p)[1]}) |\n"
    json.dump({"version":1,"id":f"locks-portion-{n}","lane":"agent","title":f"Lock files fit their manifests again, portion {n}: only entries of our own crates change","after":[],"deletes":[],"bases":{p:B[p] for p in part}},open(N+"stage.json","w"),ensure_ascii=False,indent=1)
    open(f"{D}/papers-locks-{n}.md","w").write(f"""- **What it changes:** {len(part)} workspaces that refuse every build with `--locked` since 31 December, 09:49. Crates of the OS store and channel were split on g1-m01 and most locks did not follow. Only entries and dependency lists of our own crates change; the count of outside packages by `lock-versions.py` stands in `🗑️generated/portion-{n}-versions.txt` and in the message with this order.
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, {time.strftime('%d %B, %H:%M')} at the latest): fits, table below. Every base was compared with live again when this stage was made.
- **No sample:** waived by the coordinating session on 31 December.
- **Not run:** any build in these workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

"""+w)
    print("portion",n,len(part))
