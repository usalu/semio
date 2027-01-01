#!/usr/bin/env python3
"""👥️ over-whom.py <stage> | yes <stage> "<whose word>" | test: a sum says what a stage writes, never what it goes over. For every file the stage changes or deletes this names WHOSE text of WHEN lies on live now, read from the journals of all machines, and stops (exit 1) when somebody sent that text after the yes, or when a base has changed since the yes. `yes` writes time, word, sum and the sums of the bases into stage.json; without one the time the stage's own files were last written counts. A standing yes (`standingYes`: the exact sums it may go over again, and until when) lets the same text come back. A text one of our own landings put there is nobody's work and never stops. Wanted by live-is-whole and the coordinating session, 1 January 2027, 08:46: a stage laid anew over g1-m18's text of 08:41:50 kept its sum and the yes given for it.
@see clear-for-landing.sh, stage-sum.py"""
import glob,hashlib,json,os,re,sys,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");R="/Users/Shared/semio-store/v1/origins/"
def digest(bases):
    """🧮️ One sum over what a stage goes over."""
    return hashlib.sha256(json.dumps(bases,ensure_ascii=False,sort_keys=True).encode()).hexdigest()
def judge(bases,sent,ours,yes,written,standing=None,now=None):
    """⚖️ path to (text); sent: (path, sum) to (ms, machine) of its last sending. Gives the rows and what stops."""
    since=yes["atMs"] if yes else written;rows=[];stops=[];again=set((standing or {}).get("over",[])) if (standing or {}).get("untilMs",0)>(now or time.time()*1000) else set()
    if yes and yes.get("bases")!=digest(bases):stops.append("the stage goes over other texts than at the yes")
    for p,h in sorted(bases.items()):
        if h is None:continue
        at=sent.get((p,h));mine=(p,h) in ours
        rows.append((p,h[:12],"a landing of ours" if mine else at[1] if at else "no journal names it",at[0] if at else None))
        if at and not mine and at[0]>since and h not in again:stops.append(f"{at[1]} sent {h[:12]} at {time.strftime('%T',time.localtime(at[0]/1000))}, after the {'yes' if yes else 'stage was written'}: {p[-80:]}")
    return rows,stops
def journals(want):
    """📜️ The last sending of each wanted (path, sum); the hub's repeats of somebody else's text do not count as its own."""
    out={};sums={h.encode() for _,h in want};SUM=re.compile(rb'"sha256":"([0-9a-f]{64})"')
    for f in glob.glob(R+"*/segments/*.jsonl"):
        if "/._" in f:continue
        for l in open(f,"rb"):
            m=SUM.search(l)
            if m is None or m[1] not in sums:continue
            try:e=json.loads(l)
            except ValueError:continue
            k=(e.get("path"),e.get("sha256"))
            if e.get("operation")!="put" or k not in want:continue
            t,_,o=e["hlc"].split("-",2);new=(int(t),o);old=out.get(k)
            if old is None or (o!="g1-server" and (old[1]=="g1-server" or new[0]>old[0])) or (o==old[1]=="g1-server" and new[0]<old[0]):out[k]=new
    return out
def landings(bases):
    """🛬️ The texts of these paths that a landed stage wrote."""
    out=set()
    for x in {x.split("-rollback-20")[0]+"-rollback-20" for x in os.listdir(S) if "-rollback-20" in x}:
        try:held=json.load(open(S+x.split("-rollback-20")[0]+"/stage.json",encoding="utf8"))["bases"]
        except (OSError,ValueError,KeyError):continue
        for p in held.keys()&set(bases):
            f=S+x.split("-rollback-20")[0]+"/tree/"+p
            if os.path.isfile(f):out.add((p,hashlib.sha256(open(f,"rb").read()).hexdigest()))
    return out
def main(n):
    d=json.load(open(S+n+"/stage.json",encoding="utf8"));b=d["bases"];written=max([os.path.getmtime(os.path.join(a,f)) for a,_,fs in os.walk(S+n+"/tree") for f in fs] or [0])*1000
    want={(p,h) for p,h in b.items() if h};rows,stops=judge(b,journals(want) if want else {},landings([p for p,h in b.items() if h]),d.get("yes"),written,d.get("standingYes"))
    count={}
    for p,h,who,at in rows:count.setdefault(who,[]).append((at or 0,h,p))
    for who,v in sorted(count.items()):print(f"OVER {who}: {len(v)} files, last {time.strftime('%d %b %T',time.localtime(max(v)[0]/1000)) if max(v)[0] else 'time not known'} | {max(v)[1]} {max(v)[2][-70:]}")
    print("over, as one sum:",digest(b)[:16],"| yes:",f"{d['yes']['whose'][:110]}, {time.strftime('%d %b %T',time.localtime(d['yes']['atMs']/1000))}" if d.get("yes") else "none written down, the stage's own time counts: "+time.strftime("%d %b %T",time.localtime(written/1000)))
    for s in stops:print("STOPS:",s)
    return 1 if stops else 0
def yes(n,whose):
    p=S+n+"/stage.json";d=json.load(open(p,encoding="utf8"));d["yes"]={"whose":whose,"atMs":int(time.time()*1000),"bases":digest(d["bases"])};json.dump(d,open(p+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(p+".n",p);print("written down");return 0
def test():
    b={"p":"a"*64,"n":None};s={("p","a"*64):(500,"g1-m18")};y=lambda t,x=b:{"atMs":t,"bases":digest(x),"whose":"w"}
    assert judge(b,s,set(),y(600),0)[1]==[] and len(judge(b,s,set(),y(400),0)[1])==1 and judge(b,s,{("p","a"*64)},y(400),0)[1]==[],"younger than the yes stops, unless it is ours"
    assert "other texts" in judge(b,s,set(),y(600,{"p":"c"*64}),0)[1][0] and len(judge(b,s,set(),None,400)[1])==1 and judge(b,s,set(),None,600)[1]==[] and judge(b,{},set(),None,0)[0][0][2]=="no journal names it";z={"over":["a"*64],"untilMs":1000};assert judge(b,s,set(),y(400),0,z,900)[1]==[] and len(judge(b,s,set(),y(400),0,z,1100)[1])==1 and len(judge(b,s,set(),y(400),0,{"over":["d"*64],"untilMs":1000},900)[1])==1,"a standing yes: exactly these texts, until its time";print("all good")
if __name__=="__main__":
    a=sys.argv[1:];sys.exit(test() if a==["test"] else yes(a[1],a[2]) if len(a)==3 and a[0]=="yes" else main(a[0]) if len(a)==1 else __doc__)
