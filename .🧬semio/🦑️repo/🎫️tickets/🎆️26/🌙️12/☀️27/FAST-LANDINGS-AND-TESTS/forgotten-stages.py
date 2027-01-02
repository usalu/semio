#!/usr/bin/env python3
"""🕸️ forgotten-stages.py [<page>]: which stages below `~/.local/share/semio` still fit live (every base is live's text of now), change something, never landed and are named neither CHECK-ONLY nor in the held list. Says for each whether its tests were officially green for exactly this text, the day it was last written, and its title. Reads only stage.json, the stage's own files and live's; writes the page.
@see held.py, stage-sum.py"""
import hashlib,json,os,re,sys,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");T=os.path.dirname(os.path.abspath(__file__))
SUMS={}
def sha(p):
    """🔢 The sum of a file, once per run, or None without a file."""
    if p not in SUMS:
        try:SUMS[p]=hashlib.sha256(open(p,"rb").read()).hexdigest()
        except OSError:SUMS[p]=None
    return SUMS[p]
def state(bases,deletes,live,staged):
    """🧭️ live: nothing left to land; stale: some base is no longer live's; fits: it can land as it is."""
    paths=set(bases)|set(deletes)
    if not paths:return "empty"
    if all(live(p)==(None if p in deletes else staged(p)) for p in paths):return "live"
    return "fits" if all(live(p)==bases.get(p) for p in bases) else "stale"
def main(page):
    names=sorted(x for x in os.listdir(S) if x.endswith("-stage") and os.path.isfile(S+x+"/stage.json"));landed={x.split("-stage-rollback")[0] for x in os.listdir(S) if "-stage-rollback-20" in x}
    held=open(os.popen(f"python3 -I '{T}/held.py' --where").read().strip(),encoding="utf8").read();jobs={}
    J=S+"light-turns/jobs/"
    for f in os.listdir(J):
        if f.endswith(".result"):
            try:jobs.setdefault(re.sub(r"-[0-9a-f]{8}-\d+\.result$","",f),[]).append(json.load(open(J+f,encoding="utf8")))
            except (OSError,ValueError):pass
    rows=[];count={}
    for x in names:
        n=x[:-6]
        try:d=json.load(open(S+x+"/stage.json",encoding="utf8"));b=dict(d["bases"])
        except (OSError,ValueError,KeyError):count["unreadable"]=count.get("unreadable",0)+1;continue
        gone=d.get("deletes") or [];k="check only" if "CHECK-ONLY" in x else state(b,gone,lambda p:sha(L+p),lambda p:sha(S+x+"/tree/"+p))
        if k=="fits" and n in landed:k="landed once, fits again"
        count[k]=count.get(k,0)+1
        if k not in("fits","landed once, fits again"):continue
        ran=sorted(jobs.get(x,[]),key=lambda r:float(r.get("ended") or 0));green="tests green" if ran and str(ran[-1].get("official","")).startswith("OFFICIAL yes") and ran[-1].get("same") else "tests red or old" if ran else "no tests run"
        rows.append((os.path.getmtime(S+x+"/stage.json"),n,len(b),green,"named in the held list" if re.search(r"(?<![\w-])"+re.escape(n)+r"(?![\w-])",held) else "FORGOTTEN",k,str(d.get("title",""))[:170].replace("|","/").replace("\n"," ")))
    rows.sort(reverse=True);out=["# Stages that fit live and have not landed","",f"Made {time.strftime('%d %B %Y, %H:%M')} by `forgotten-stages.py`. All stages looked at: {len(names)}: "+", ".join(f"{k} {v}" for k,v in sorted(count.items()))+".","","Fitting says only that no base has changed; whether a stage is still wanted its author decides.","","| written | stage | files | tests | held list | title |","|---|---|---|---|---|---|"]
    out+=[f"| {time.strftime('%d %b %H:%M',time.localtime(t))} | `{n}` | {f} | {g} | {h}{'; landed once' if k!='fits' else ''} | {title} |" for t,n,f,g,h,k,title in rows]
    open(page,"w",encoding="utf8").write("\n".join(out)+"\n");print(count);f=[r for r in rows if r[4]=="FORGOTTEN"];print("fit:",len(rows),"| forgotten:",len(f),"| of these with green tests:",sum(r[3]=="tests green" for r in f));[print(time.strftime("%d %b",time.localtime(r[0])),r[1],r[2],r[3]) for r in f[:45]]
def test():
    l={"a":"1","b":"2"}.get
    assert state({"a":"1"},[],l,lambda p:"9")=="fits" and state({"a":"0"},[],l,lambda p:"9")=="stale" and state({"a":"0"},[],l,lambda p:"1")=="live" and state({"n":None},[],l,lambda p:"9")=="fits" and state({"b":"2"},["b"],l,lambda p:None)=="fits" and state({"n":"5"},["n"],l,lambda p:None)=="live" and state({},[],l,l)=="empty";print("all good")
if __name__=="__main__":test() if sys.argv[1:]==["test"] else main(sys.argv[1] if len(sys.argv)>1 else T+"/forgotten-stages-"+time.strftime("%Y-%m-%d")+".md")
