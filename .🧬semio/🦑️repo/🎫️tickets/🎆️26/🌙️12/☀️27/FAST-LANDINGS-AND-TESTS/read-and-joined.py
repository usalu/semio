#!/usr/bin/env python3
"""🤲️ read-and-joined.py <stage> | test: which own, never sent texts a stage may replace because they were read and joined into it (coordinating session, 2 January 2027, 01:55, after the user's word that whatever writes on the Macs are the user's own sessions). `"readAndJoined"` in the stage.json: `by` (live-is-whole, when) and `texts`, each with `machine`, `path`, the whole `sha256`, `carried` (what of it the stage holds) and `leftOut` (what not, and why). It counts like a yes for exactly this text on this Mac: another sum, another Mac, a text the hub does not keep, or a file worker-readiness has to be asked about stops as before. One faulty row makes the whole record void. Every Mac still has to answer.
For a stage the coordinating session names by its whole sum in `~/.local/share/semio/fast-landings/own-texts-by-list.txt` (`yes <sum> | its word`; the first is nest and the hub, 2 January 2027, 02:55) the texts may stand in a file beside stage.json instead: `list` its name, `listSha256` its sum, a JSON list whose rows say in `says` either `contained` or `left out because …`.
@see own-texts.py, exposed-but-off.py, who-stands-for-it.py"""
import hashlib,json,os,re,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");ALLOWED=S+"fast-landings/own-texts-by-list.txt"
def listed(y,folder,sum_,allowed):
    """📜️ The texts of a list file as rows of the record. Gives the record with them, or what is wrong."""
    name=str(y.get("list") or "");f=os.path.join(folder or "",name)
    if "texts" in y or not folder or not name or os.path.basename(name)!=name:return None,["a list stands beside stage.json, by its name, and alone"]
    if not sum_ or not any(l.split("|")[0].split()==["yes",sum_] and len(l.split("|",1)[-1].strip())>=20 for l in allowed.split("\n") if "|" in l):return None,["the coordinating session has allowed no list for this sum"]
    try:b=open(f,"rb").read()
    except OSError:return None,["the list is not there: "+name]
    if hashlib.sha256(b).hexdigest()!=y.get("listSha256"):return None,["the list has another sum than stage.json says"]
    try:t=json.loads(b)
    except ValueError:return None,["the list cannot be read"]
    if not isinstance(t,list) or not all(isinstance(x,dict) for x in t):return None,["the list is no list of texts"]
    out=[]
    for x in t:
        w=str(x.get("says") or "").strip();why=w.removeprefix("left out because").strip(" :") if hasattr(w,"removeprefix") else w.replace("left out because","",1).strip(" :");out.append({**x,"carried":"contained" if w=="contained" else "nothing" if w.startswith("left out because") else "","leftOut":"nothing" if w=="contained" else why})
    return {"by":y.get("by"),"texts":out},[]
def whole(stage):
    """🗂️ The stage.json of a stage, its list read into the record when it has one."""
    d=json.load(open(S+stage+"/stage.json",encoding="utf8"));y=d.get("readAndJoined")
    if isinstance(y,dict) and "list" in y:
        sum_=subprocess.run([sys.executable,"-I",os.path.join(os.path.dirname(os.path.abspath(__file__)),"stage-sum.py"),stage],capture_output=True,text=True).stdout.split(" ")[0]
        try:allowed=open(ALLOWED,encoding="utf8").read()
        except OSError:allowed=""
        got,bad=listed(y,S+stage,sum_,allowed);d["readAndJoined"]=got if got else {"by":y.get("by"),"wrong":bad}
    return d
def rows(d):
    """📖️ The named texts as (Mac, path, sum), and what is wrong with the record; a wrong one names nothing."""
    y=d.get("readAndJoined")
    if y is None:return set(),[]
    if isinstance(y,dict) and y.get("wrong"):return set(),list(y["wrong"])
    if not isinstance(y,dict) or not isinstance(y.get("texts"),list) or not y["texts"]:return set(),["it is not a record with texts"]
    bad=[] if str(y.get("by") or "").startswith("live-is-whole") else ["it does not say that live-is-whole has read them"];said=lambda r,k:str(r.get(k) or "").strip()
    for r in y["texts"]:
        if not isinstance(r,dict):bad.append("a text is not a record");continue
        if not(re.fullmatch(r"g1-m\d\d",str(r.get("machine"))) and said(r,"path") and re.fullmatch(r"[0-9a-f]{64}",str(r.get("sha256")))):bad.append("not named whole: "+str(r.get("path"))[-60:])
        elif not said(r,"carried") or len(said(r,"leftOut"))<10 and said(r,"leftOut")!="nothing":bad.append("what was carried over or left out is not said: "+r["path"][-60:])
        elif r["path"] not in d["bases"]:bad.append("the stage does not hold the file: "+r["path"][-60:])
    return (set(),bad) if bad else ({(r["machine"],r["path"],r["sha256"]) for r in y["texts"]},[])
def split(own,d,kept,careful):
    """⚖️ own: (m07, path, sum, ...). Gives those that pass, those that stop, and what is wrong with the record."""
    named,bad=rows(d);go=[o for o in own if ("g1-"+o[0],o[1],o[2]) in named and not careful(o[1]) and kept("g1-"+o[0],o[1],o[2])];return go,[o for o in own if o not in go],bad
def covered(line,named):
    """🔎️ Whether a line of exposed-before-a-landing.py (Mac, twelve signs of the sum, end of the path) is about a named text."""
    m=re.search(r" (g1-m\d\d) ([0-9a-f]{12}) (.+)$",line);return bool(m) and any(x==m[1] and s.startswith(m[2]) and p[-90:]==m[3] for x,p,s in named)
def test():
    a,b="1"*64,"2"*64;r=lambda **k:{"machine":"g1-m07","path":"p/x.rs","sha256":a,"carried":"the second test","leftOut":"nothing",**k};d=lambda *t,**k:{"bases":{"p/x.rs":"3"*64,"q":None},"readAndJoined":{"by":"live-is-whole, 2 January, 3:00","texts":list(t),**k}};yes=lambda *_:True;no=lambda *_:False;o=("m07","p/x.rs",a,"asked now")
    assert split([o],d(r()),yes,no)==([o],[],[]) and split([o],{"bases":{}},yes,no)==([],[o],[])
    for other in(("m07","p/x.rs",b,""),("m10","p/x.rs",a,""),("m07","q",a,"")):assert split([o,other],d(r()),yes,no)[:2]==([o],[other])
    assert split([o],d(r()),no,no)[1]==[o] and split([o],d(r()),yes,yes)[1]==[o],"not secured, or a file to ask about"
    for w in(d(r(),by="change-sets"),d(),d(r(carried="")),d(r(leftOut="old")),d(r(sha256=a[:12])),d(r(machine="m07")),d(r(path="z")),d(r(),r(carried=" ")),{"bases":{},"readAndJoined":True},d("x")):g=split([o],w,yes,no);assert g[:2]==([],[o]) and g[2],w
    import tempfile
    with tempfile.TemporaryDirectory() as t:
        def lay(rows_,**k):
            b=json.dumps(rows_).encode();open(t+"/own.json","wb").write(b);return {"by":"live-is-whole, 3:00","list":"own.json","listSha256":hashlib.sha256(b).hexdigest(),**k}
        w={k:v for k,v in r(says="contained").items() if k not in("carried","leftOut")};yes_="yes abc | coordinating session, 2 January, 02:55";go=lambda y,sum_="abc",a=yes_:listed(y,t,sum_,a);full=lambda y:split([o],{"bases":{"p/x.rs":"3"*64},"readAndJoined":go(y)[0]},yes,no)
        assert full(lay([w]))==([o],[],[]) and full(lay([{**w,"says":"left out because: an older half of the same test"}]))==([o],[],[])
        for bad in("","left out because","left out because old","read"):assert full(lay([{**w,"says":bad}]))[0]==[],bad
        assert go(lay([w]),"abd")[1] and go(lay([w]),a="")[1] and go(lay([w]),a="yes abc |")[1] and go(lay([w],listSha256="0"*64))[1] and go(lay([w],list="../own.json"))[1] and go(lay([w],list="no.json"))[1] and go(lay({"a":1}))[1] and go(lay([w],texts=[]))[1] and go(lay(["x"]))[1]
        assert rows({"bases":{},"readAndJoined":{"wrong":["w"]}})==(set(),["w"])
    n=rows(d(r()))[0];assert covered("EXPOSED, own lines would go g1-m07 "+a[:12]+" p/x.rs",n) and not covered("EXPOSED, own lines would go g1-m10 "+a[:12]+" p/x.rs",n) and not covered("EXPOSED, own lines would go g1-m07 "+b[:12]+" p/x.rs",n) and not covered("nobody",n);print("all good")
def main(stage):
    d=whole(stage);n,bad=rows(d)
    for w in bad:print("THE RECORD readAndJoined DOES NOT HOLD:",w)
    for r in d["readAndJoined"]["texts"] if n else ():print("READ AND JOINED:",r["machine"],"|",r["sha256"][:12],"| carried:",str(r["carried"])[:160],"| left out:",str(r["leftOut"])[:160],"|",r["path"][-70:])
    print(len(n),"texts named");return 1 if bad else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
