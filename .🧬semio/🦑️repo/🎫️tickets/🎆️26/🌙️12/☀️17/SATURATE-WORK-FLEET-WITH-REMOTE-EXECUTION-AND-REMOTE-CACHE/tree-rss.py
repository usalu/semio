import subprocess,sys,time,json
root=int(sys.argv[1]);out=sys.argv[2]
peak=0
while True:
    ps=subprocess.run(["ps","-axo","pid=,ppid=,rss=,comm="],capture_output=True,text=True).stdout.split("\n")
    rows={};kids={}
    for l in ps:
        p=l.split(None,3)
        if len(p)<4: continue
        pid,pp,rss=int(p[0]),int(p[1]),int(p[2]);rows[pid]=(rss,p[3]);kids.setdefault(pp,[]).append(pid)
    if root not in rows: break
    st=[root];tot=0;names=[]
    while st:
        x=st.pop();tot+=rows[x][0];names.append(rows[x][1].split("/")[-1]);st+=kids.get(x,[])
    mb=tot//1024
    if mb>peak: peak=mb;open(out,"w").write(json.dumps({"peakMB":peak,"procs":len(names),"at":time.time()}))
    time.sleep(2)
