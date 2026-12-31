"""⏪️ Names what one machine sent since a time that may have put an OLD text over a newer one: (a) the content had been sent for that path before, by anybody (a return to an earlier state); (b) the base it names is not the head at that moment (it never saw the text it replaced); (c) with --mtimes, the file was written on that machine before the text it replaced was sent. Reads the journals on the hub; --mtimes asks the machine once. Usage: python3 -I old-over-new.py <g1-m16> <HH:MM> [--mtimes]"""
import glob,json,os,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";m,at=sys.argv[1:3];T0=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+at,"%Y-%m-%d %H:%M"));E={}
mine=set()
for f in glob.glob(f"/Users/Shared/semio-store/v1/origins/{m}/segments/*.jsonl"):
    if os.path.getmtime(f)<T0:continue
    for l in open(f,encoding="utf8"):
        d=json.loads(l)
        if int(d["hlc"].split("-")[0])/1000>=T0 and d.get("operation")=="put" and not d["path"].startswith(".git/"):mine.add(d["path"])
b={p.encode() for p in mine}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/g1-*/segments/*.jsonl"):
    for l in open(f,"rb"):
        i=l.find(b'"path":"')
        if i>=0 and l[i+8:l.find(b'"',i+8)] in b:d=json.loads(l);E.setdefault(d["path"],[]).append((d["hlc"],f.split("/")[6],d.get("sha256"),d.get("base"),d.get("operation")))
t=lambda h:int(h.split("-")[0])/1000;F=lambda x:time.strftime("%d %T",time.localtime(x));old=[];blind=[];n=0;over=[]
for p,r in E.items():
    r.sort()
    for i,(h,o,s,ba,op) in enumerate(r):
        if o!=m or t(h)<T0 or op!="put":continue
        n+=1;before=r[:i]
        if not before:continue
        head=before[-1]
        if s==head[2]:continue
        if any(x[2]==s for x in before):old.append((p,h,s,head))
        if ba!=head[2]:blind.append((p,h,s,ba,head))
        if head[1]!=m:over.append((p,h,s,head))
print(F(time.time()),m,"sent",n,"puts for",len(mine),"paths since",at,"| returned to an earlier text",len(old),"| did not know the text it replaced",len(blind),"| replaced a text of another machine",len(over))
for p,h,s,x in old:print("  OLD TEXT",F(t(h)),s[:8],"over",x[2] and x[2][:8],"of",x[1],F(t(x[0])),"|",p[-100:])
for p,h,s,ba,x in blind:print("  BLIND",F(t(h)),s[:8],"base",str(ba)[:8],"but head was",str(x[2])[:8],"of",x[1],F(t(x[0])),x[4],"|",p[-90:])
if "--mtimes" in sys.argv:
    z=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(z);z.loader.exec_module(M);P=sorted({p for p,*_ in over});q=M.read(m,P,90,30) or {}
    for p,h,s,x in over:
        y=q.get(p) or {}
        if y.get("sha256")==s and y.get("mtimeMs") and y["mtimeMs"]/1000<t(x[0]):print("  WRITTEN EARLIER",F(y["mtimeMs"]/1000),"than the text it replaced",F(t(x[0])),"of",x[1],"|",p[-95:])
        elif not y:print("  not known when written |",p[-95:])
