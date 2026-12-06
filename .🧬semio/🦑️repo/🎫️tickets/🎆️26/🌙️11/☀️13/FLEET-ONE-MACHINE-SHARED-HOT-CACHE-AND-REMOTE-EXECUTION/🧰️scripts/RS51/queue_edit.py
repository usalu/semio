import os,re,sys
Q="queue.txt";LOG="../../🗑️generated/H403/train.log"
mode=sys.argv[1]
RS="/Users/ueli/semio-wave-sp/1205/RS51/"
ren={"FO1c":("FO1d",RS+"FO1","HOLD-RS51"),"SR2h":("SR2i",RS+"SR2","LP1b,HOLD-RS51"),"GI1f":("GI1g",RS+"GI1","LP1b,HOLD-RS51"),"LB1":("LB1b",RS+"LB1","GI1g,HOLD-RS51")}
log=open(LOG,encoding="utf8").read().splitlines();started={};ended=set()
for line in log:
    m=re.search(r" (START|END) (\S+?):? ",line)
    if m and m.group(1)=="START":started[m.group(2)]=line
    elif m:ended.add(m.group(2))
fl="\n".join(v for k,v in started.items() if k not in ended)
lines=open(Q,encoding="utf8").read().split("\n");out=[]
if mode=="hold":
    for l in lines:
        q=l.split(" ")
        if len(q)>1 and q[0] in ren:
            n,path,aft=ren[q[0]]
            assert q[1] not in fl and path not in fl,("in flight",q[0])
            q=[n,path]+([aft] if aft else [])+q[3:] if False else [n,path,aft]
        elif len(q)>2:
            a=q[2].split(",")
            a=[ren[x][0] if x in ren else x for x in a]
            q=q[:2]+[",".join(a)]+q[3:]
        out.append(" ".join(q))
elif mode=="release":
    for l in lines:
        q=l.split(" ")
        if len(q)>2 and "HOLD-RS51" in q[2]:
            a=[x for x in q[2].split(",") if x!="HOLD-RS51"];q=q[:2]+([",".join(a)] if a else [])+q[3:]
        out.append(" ".join(q))
t=Q+".tmp.rs51";open(t,"w",encoding="utf8").write("\n".join(out));os.replace(t,Q)
print("ok",mode)
