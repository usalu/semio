#!/usr/bin/env python3
"""📏️ large-file-sizes.py <stage> [--write]: what every Mac holds of the stage's files over 1 MB, which nobody can read over the mesh yet: size and time by the verb `listing`, beside those of live and the stage. With --write it goes into stage.json as `largeFilesSeen`, and each Mac that gave a size into `ownTextsUnaskedAllowed` and `ownTextsReplacedKnown` for exactly that file. Only for lock files: "a lock is a file Cargo makes; the 'not blind' was for people's work. If a Mac holds its own, its size and time go into the record" (coordinating session, 2 January 2027, 04:30). A running Mac without an answer is never entered, so the landing stops there.
@see own-texts.py"""
import concurrent.futures as cf,json,os,subprocess,sys,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T)
def sizes(answer,paths):
    """🧾️ path to (bytes, time), or None when it is not there, from the rows of a listing; a path whose folder gave no row is left out."""
    out={}
    for w in answer.get("rows",[]):
        have={e[0]:(e[2],e[3]) for e in w.get("entries") or []}
        for p in paths:
            if os.path.dirname(p)==w.get("dir") and not w.get("error"):out[p]=have.get(os.path.basename(p))
    return out
def ask(m,paths):
    try:r=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":sorted({os.path.dirname(p) for p in paths})},ensure_ascii=False)],capture_output=True,text=True,timeout=120,cwd=L).stdout;return sizes(json.loads(r[r.index('{"'):].split("\n")[0])["result"],paths)
    except(OSError,ValueError,KeyError,subprocess.SubprocessError):return None
def test():
    a={"rows":[{"dir":"h","entries":[["Cargo.lock","file",7,9.0]]},{"dir":"g","error":"missing"}]};assert sizes(a,["h/Cargo.lock","h/x","g/y"])=={"h/Cargo.lock":(7,9.0),"h/x":None};print("all good")
def main(stage,write):
    import macs
    f=S+stage+"/stage.json";d=json.load(open(f,encoding="utf8"));big=[p for p in d["bases"] if os.path.getsize(S+stage+"/tree/"+p)>1<<20]
    if not big or any(os.path.basename(p)!="Cargo.lock" for p in big):print("no file over 1 MB, or one that is no lock:",*big);return 1
    M=macs.asked()
    with cf.ThreadPoolExecutor(6) as e:got=dict(zip(M,e.map(lambda m:ask(m,big),M)))
    seen=[]
    for p in big:
        print(p,"| live",os.path.getsize(L+p),"| stage",os.path.getsize(S+stage+"/tree/"+p))
        for m in M:
            if got[m] is None or p not in got[m]:print("  NO ANSWER g1-"+m);continue
            v=got[m][p];seen.append({"machine":"g1-"+m,"path":p,"bytes":v and v[0],"at":v and time.strftime("%Y-%m-%d %H:%M",time.localtime(v[1]/1000))});print("  g1-"+m,*(["not there"] if v is None else [v[0],seen[-1]["at"],"size of live" if v[0]==os.path.getsize(L+p) else "ITS OWN SIZE"]))
    if write:
        d["largeFilesSeen"]=seen;names=[f"{x['machine']}:{x['path']}" for x in seen];d["ownTextsUnaskedAllowed"]=names;d["ownTextsReplacedKnown"]=sorted({x["machine"] for x in seen});json.dump(d,open(f+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(f+".n",f);print("written for",len(names))
    return 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1],"--write" in sys.argv) if sys.argv[1:] else __doc__)
