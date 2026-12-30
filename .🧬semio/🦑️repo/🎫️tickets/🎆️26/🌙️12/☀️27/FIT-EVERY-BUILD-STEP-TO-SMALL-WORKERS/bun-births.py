"""counts new bun/node processes for 40 s by parent command; reads only"""
import subprocess,time,collections,re
seen=set();c=collections.Counter();first=True;end=time.time()+40
def ps():
    o=subprocess.run(["ps","-axo","pid=,ppid=,etime=,command="],capture_output=True,text=True,errors="replace").stdout.split("\n");r={}
    for l in o:
        p=l.split(None,3)
        if len(p)==4:r[int(p[0])]=(int(p[1]),p[2],p[3])
    return r
short=lambda s:re.sub(r"/[^ ]*/","",s)[:95]
n=0
while time.time()<end:
    r=ps();n+=1
    for p,(q,e,s) in r.items():
        if p in seen:continue
        seen.add(p)
        if first or not re.search(r"(/bun|/node)( |$)",s.split(" -")[0]+" "):continue
        c[(short(s),short(r.get(q,(0,"","?"))[2]))]+=1
    first=False;time.sleep(.4)
print(n,"looks;",sum(c.values()),"new bun/node in 40 s")
for (a,b),k in c.most_common(12):print(k,"|",a,"| from:",b)
