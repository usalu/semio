"""👂️ Rings when somebody on another Mac answers one of my open entries on the board: a new line in a g1-m*.jsonl that names its id, or a new entry of a Mac about one of the places. Reads only what was added since its start. Usage, from the checkout root: python3 -I answer-bell.py <hours> <id or word of a place>…"""
import glob,json,os,sys,time
G=".🧬semio/🦑️repo/🚧️blockers/g1-m*.jsonl";W=sys.argv[2:];at={f:sum(1 for _ in open(f,encoding="utf8",errors="replace")) for f in glob.glob(G)};end=time.time()+3600*float(sys.argv[1]);print(time.strftime("%T"),len(at),"files watched",flush=True)
while time.time()<end:
    time.sleep(60);hit=[]
    for f in glob.glob(G):
        try:L=open(f,encoding="utf8",errors="replace").read().split("\n")
        except OSError:continue
        for l in L[at.get(f,0):]:
            if l.strip() and any(w in l for w in W):hit.append(os.path.basename(f)+" | "+l[:1500])
        at[f]=max(at.get(f,0),len([1 for l in L if l.strip()]))
    if hit:print(time.strftime("%T"),"ANSWER?",*hit[:8],sep="\n");sys.exit(0)
