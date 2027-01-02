"""🩹 A small securing round at a Mac in need: only files written since a given minute, in the folders where somebody worked lately, those with the youngest files first; of each few folders the newest texts first, 20 at a time. It only reads there and waits a second between two questions. It ends at once when an answer takes over five seconds or fails, or when the Mac's record says less than <floor> GiB free or is older than three minutes. By the word of the coordinating session for g1-m15 (2 January 2027, 00:11). What was not looked at is said. Usage: small-round.py <m15> "01.01.2027 22:46" <floor>"""
import glob,gzip,importlib.util,json,os,sys,time
H=os.path.dirname(os.path.abspath(__file__));sys.dont_write_bytecode=True;s=importlib.util.spec_from_file_location("u",H+"/secure-unsent.py");u=importlib.util.module_from_spec(s);s.loader.exec_module(u)
m,since,floor=sys.argv[1],time.mktime(time.strptime(sys.argv[2],"%d.%m.%Y %H:%M")),float(sys.argv[3]);o=u.own();LONG=[0];say=lambda *a:print(time.strftime("%T"),*a,flush=True)
class End(Exception):pass
def room():
    h=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/host.json"));f=h["disk"]["freeBytes"]/2**30;age=time.time()-h["atMs"]/1000
    if f<floor or age>180:raise End(f"{f:.2f} GiB free, record {age:.0f} s old")
    return f
def timed(f,*a):
    room();time.sleep(1);t=time.time();r=f(*a);d=time.time()-t;LONG[0]=max(LONG[0],d)
    if r is None or d>5:raise End(f"an answer took {d:.1f} s"+(" and was none" if r is None else ""))
    return r
read=o.ask;o.ask=lambda m,p:timed(read,m,p)
old=u.state(m);youth={}
for l in gzip.open(sorted(glob.glob(u.RECORD+f"g1-{m}.files-*.tsv.gz"))[-1],"rt",encoding="utf8"):
    p,_,at=l.rstrip("\n").split("\t");d=os.path.dirname(p);youth[d]=max(youth.get(d,0),int(at))
for p,(n,at) in old["seen"].items():d=os.path.dirname(p);youth[d]=max(youth.get(d,0),at)
todo=sorted(old["hot"],key=lambda d:-youth.get(d,0));known=set(todo);all_=len(todo);done=0;total={};young=0;put=u.journals();say(m,"folders to ask",all_,"free",round(room(),2))
def batch(found):
    found.sort(key=lambda x:-x[2])
    for k in range(0,len(found),20):
        rows=u.keep(m,found[k:k+20],o);u.note(m,rows,{"look":"small round since "+sys.argv[2]})
        for r in rows:total[r[4]]=total.get(r[4],0)+1
try:
    found=[];asks=0
    while todo:
        part,todo=todo[:200],todo[200:];r=timed(lambda:u.listing(o,m,part));asks+=1;rest=r.get("rest") or [];todo=rest+todo;done+=len(part)-len(rest)
        for w in r["rows"]:
            for e in w.get("entries",[]):
                if e[3]/1000<since:continue
                p=(w["dir"]+"/" if w["dir"] else "")+e[0]
                if e[1]=="d" and p not in known and not p.startswith((".git/",".cache")) and "node_modules" not in p:known.add(p);todo.insert(0,p)
                elif e[1]=="f" and list(old["seen"].get(p,()))!=[e[2],e[3]]:young+=1;found.append((p,e[2],e[3]/1000,"new" if p not in put else "changed"))
        if asks%5==0 or not todo:batch(found);found=[];say("folders",done,"young files",young,total,"longest answer",round(LONG[0],1),"s, free",round(room(),2))
    say("TO THE END",total)
except End as x:say("ENDED EARLY:",x,"| folders not asked",len(todo),"of",all_,"|",total)
