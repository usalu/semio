#!/usr/bin/env python3
"""✂️ cut-in-two.py <stage> <name of the first> <name of the second> [<end of a path>...]: cuts a stage into two with unchanged texts. First go its new files and those whose path ends with one of the given ends; the rest goes second and waits for the first. Both on hold; prints both sums. The whole stage stays as it is, on hold."""
import json,os,shutil,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");flat=lambda p:p.replace("\ufe0f","")
ask=lambda *c:subprocess.run([sys.executable,"-I",*c],capture_output=True,text=True,cwd=T).stdout.strip()
def halves(bases,ends):
    """🪓️ The paths of both halves; every end has to fit exactly one path."""
    hit={e:[p for p in bases if flat(p).endswith(flat(e))] for e in ends};assert all(len(v)==1 for v in hit.values()),hit
    first=[p for p,b in bases.items() if b is None or p in [v[0] for v in hit.values()]];return first,[p for p in bases if p not in first]
def main(src,one,two,ends):
    d=json.load(open(S+src+"/stage.json",encoding="utf8"));assert not d.get("deletes"),"it deletes files: cut it by hand"
    first,rest=halves(d["bases"],ends);assert first and rest
    for n,ps,w in((one,first,"first"),(two,rest,"second")):
        t=S+n+"-stage";assert not os.path.exists(t),t
        for p in ps:os.makedirs(os.path.dirname(t+"/tree/"+p),exist_ok=True);shutil.copyfile(S+src+"/tree/"+p,t+"/tree/"+p)
        e={**d,"id":n,"title":d["title"][:180]+f" ({w} of two)","laidBy":str(d.get("laidBy"))+"; cut in two by fast-landings, texts unchanged","bases":{p:d["bases"][p] for p in ps},"after":[] if w=="first" else [one+"-stage"]};e.pop("approvedBy",0)
        json.dump(e,open(t+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);ask("held.py","--hold",n+"-stage","cut in two, waits for its entry");print(ask("stage-sum.py",n+"-stage"),*["\n   "+p[-90:] for p in ps])
    ask("held.py","--hold",src,"lands only in its two halves")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert halves({"a/new":None,"b/🟦️.ts":"1","c/🟦️.ts":"2"},["b/🟦.ts"])==(["a/new","b/🟦️.ts"],["c/🟦️.ts"]);print("all good")
    elif len(sys.argv)>3:main(sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4:])
    else:print(__doc__)
