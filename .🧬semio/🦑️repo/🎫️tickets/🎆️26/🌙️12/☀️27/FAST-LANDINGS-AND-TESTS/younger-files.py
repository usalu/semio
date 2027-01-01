#!/usr/bin/env python3
"""🐣️ younger-files.py <stage> <YYYY-MM-DD HH:MM:SS of the would-promote's start> | test: a would-promote takes five minutes, and in the daytime somebody's tool file always arrives meanwhile, so that a look for `none younger` never ends. Says for each younger file of the packed tools whether it has to do with the stage: named by a file of it or naming one, over any number of steps among the younger ones and one step to the stage; and which Mac has really taken over live with that very text since. All apart, and each proven by a take-over: the run still says what it said. THE RULE (coordinating session, 1 January 2027, 14:30): a younger tool file does not stop a lift when it is apart from the stage in both directions AND a Mac has really taken over live with it since; otherwise it stops. A take-over counts only from a Mac that HAD the text by then: the hub, or one whose queue stood at 0 in a record between the file's arrival on live and the take-over (arrival-lag.py, every two minutes); a slow Mac takes over its own older tree (g1-m07, 1 January 2027, 14:56, without the file). Exit 0 only then; clear-for-landing.sh asks it.
@see before-go.py, live-can-be-promoted.py"""
import glob,hashlib,json,os,re,sys,time
T=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/Documents/semio/");S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/"
def names(path,text):return {os.path.normpath(os.path.join(os.path.dirname(path),x)) for x in re.findall(r"""["'](\.\.?/[^"'\n]+)["']""",text)}
def tied(young,stage,links):
    """🔗️ The younger files that name a file of the stage or are named by one."""
    return sorted(y for y in young if links.get(y,set())&stage or any(y in links.get(s,set()) for s in stage))
def had(mac,t,x,rows):
    """📥️ rows: (time, Mac, queue). Whether this Mac had laid everything sent until t before it took over at x."""
    return mac=="g1-server" or any(m==mac and t<=a<=x and q==0 for a,m,q in rows)
def good(young,near,taken):
    """⚖️ The rule: none tied, each taken over by some Mac since."""
    return not near and all(taken.get(p) for p in young)
def test():
    R=[(10,"g1-m14",0),(10,"g1-m07",90),(40,"g1-m07",0)];assert had("g1-m14",5,20,R) and not had("g1-m07",5,20,R) and not had("g1-m14",12,20,R) and had("g1-server",5,6,[]);assert tied({"a","b","c"},{"s"},{"a":{"s"},"s":{"b"},"c":{"x"}})==["a","b"] and names("d/x.ts",'import "../y.ts"')=={"y.ts"};assert good({"a"},[],{"a":["g1-m14"]}) and good(set(),[],{}) and not good({"a"},["a"],{"a":["g1-m14"]}) and not good({"a","b"},[],{"a":["g1-m14"],"b":[]});print("all good")
def main(stage,start):
    import importlib.util
    s=importlib.util.spec_from_file_location("g",T+"/live-can-be-promoted.py");g=importlib.util.module_from_spec(s);s.loader.exec_module(g);t0=time.mktime(time.strptime(start,"%Y-%m-%d %H:%M:%S"));seen=set()
    for x in glob.glob(g.C+"*/current.json"):
        try:seen|={r["path"] for r in json.load(open(os.path.dirname(x)+"/"+json.load(open(x))["digest"]+".json",encoding="utf8"))["files"]}
        except(OSError,ValueError,KeyError):pass
    b=set(json.load(open(S+stage+"/stage.json",encoding="utf8"))["bases"]);young={p for p in seen if os.path.isfile(L+p) and os.path.getmtime(L+p)>=t0};read=lambda p:open(p,encoding="utf8",errors="replace").read();links={p:names(p,read(L+p)) for p in young};links.update({p:names(p,read(S+stage+"/tree/"+p)) for p in b if os.path.isfile(S+stage+"/tree/"+p)})
    near=tied(young,b,links);took,taken={},{};lag=[]
    for l in open(T+"/🗑️generated/arrival-lag.tsv",encoding="utf8"):
        c=l.rstrip("\n").split("\t")
        try:a=time.mktime(time.strptime(c[0],"%Y-%m-%d %H:%M"));lag.append((a,c[1],int(c[2]))) if a>t0-300 else None
        except(ValueError,IndexError):pass
    for m in g.ALL:
        try:took[m]=json.load(open(R+m+"/promoted.json",encoding="utf8"))["promotedAtMs"]/1000
        except(OSError,ValueError,KeyError):pass
    for p in sorted(young,key=lambda p:os.path.getmtime(L+p)):
        t=os.path.getmtime(L+p);w=[f"{m} {time.strftime('%T',time.localtime(x))}" for m,x in took.items() if x>t+1 and had(m,t,x,lag)];taken[p]=w;print("TIED " if p in near else "apart",time.strftime("%T",time.localtime(t)),"| taken over with it:",", ".join(w) or "nobody yet","|",p[-95:])
    print(len(young),"younger,",len(near),"tied to the stage,",sum(not w for w in taken.values()),"taken over by nobody yet");return 0 if good(young,near,taken) else 1
if __name__=="__main__":test() if sys.argv[1:]==["test"] else sys.exit(main(*sys.argv[1:3])) if len(sys.argv)==3 else print(__doc__)
