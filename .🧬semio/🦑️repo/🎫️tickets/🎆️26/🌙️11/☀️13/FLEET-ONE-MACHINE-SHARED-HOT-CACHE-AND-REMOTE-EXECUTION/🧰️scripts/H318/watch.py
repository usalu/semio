import subprocess,sys,time,re,os
root=int(sys.argv[1]);err=sys.argv[2]
ps=subprocess.run(["ps","-axo","pid=,ppid=,rss=,etime=,command="],capture_output=True,text=True).stdout.splitlines()
rows=[]
for l in ps:
    p=l.split(None,4)
    if len(p)<5:continue
    rows.append((int(p[0]),int(p[1]),int(p[2]),p[3],p[4]))
kids={}
for r in rows:kids.setdefault(r[1],[]).append(r)
tree=[];st=[root]
alive=any(r[0]==root for r in rows)
while st:
    x=st.pop()
    for r in kids.get(x,[]):tree.append(r);st.append(r[0])
rss=sum(r[2] for r in tree)+sum(r[2] for r in rows if r[0]==root)
txt=open(err,errors="replace").read()
ph=re.findall(r"last phase started: (\S+)",txt);fa=re.findall(r"Verifying graph (\w+): (\d+) of (\d+)",txt)
own=re.findall(r"graph-phase:owners:(\d+):(\d+)",txt)+re.findall(r"Inferring projects: (\d+) of (\d+)",txt)[-1:]
print(time.strftime("%H:%M"),"alive",alive,"treeRSS_MB",rss//1024,"procs",len(tree)+1,"phase",ph[-1] if ph else None,"last",fa[-1] if fa else None,"owners",own[-1] if own else None)
print("  top:",[(r[0],r[2]//1024,r[4][-90:].encode('ascii','ignore').decode()) for r in sorted(tree,key=lambda r:-r[2])[:4]])
