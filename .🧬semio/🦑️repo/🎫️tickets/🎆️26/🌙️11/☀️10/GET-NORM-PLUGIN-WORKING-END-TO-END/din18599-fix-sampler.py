import subprocess,re,sys,time,collections
out=sys.argv[1]
peak=collections.defaultdict(lambda:(0,""))
while True:
    rows={}
    for l in subprocess.run(["ps","-axo","pid=,ppid=,rss=,command="],capture_output=True,text=True).stdout.splitlines():
        p=l.split(None,3)
        if len(p)==4: rows[int(p[0])]=(int(p[1]),int(p[2])/1024,p[3])
    kids=collections.defaultdict(list)
    for pid,(pp,r,c) in rows.items(): kids[pp].append(pid)
    for pid,(pp,r,c) in rows.items():
        m=re.search(r"--crate-name (commands|oracle|manifest|behavior|report|live|mode|checks|outliner|diagrams|viewport|properties|panels|history_law|reload_law|semio_s_artifact_norm_din18599_editor)\b",c)
        if m and "rustc" in c.split()[0:2].__str__()+c[:200]:
            tot=0;stack=[pid];names=[]
            while stack:
                x=stack.pop();tot+=rows[x][1];names.append(rows[x][2].split()[0].split("/")[-1]);stack+=kids.get(x,[])
            k=m.group(1)
            if tot>peak[k][0]: peak[k]=(tot,",".join(sorted(set(names))))
    with open(out,"w") as f:
        for k,(v,n) in sorted(peak.items()): f.write(f"{k} {v:.0f} {n}\n")
    time.sleep(2)
