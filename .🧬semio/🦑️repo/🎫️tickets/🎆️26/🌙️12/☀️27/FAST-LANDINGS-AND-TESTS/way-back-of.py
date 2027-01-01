#!/usr/bin/env python3
"""↩️ way-back-of.py <joint stage> <name>: lays the way back of a landing in two stages, `<name>-1-stage` (the old texts of what it changes) and `<name>-2-stage` (what it brings new goes away), and tries both ways in an empty folder on the files alone: new files, changed ones, old texts, new ones away. After each step no import of these files leads nowhere, at the end every file has the text of today. Starts no program. Both stages stay held. Exit 0 only when all of it holds.
@see gathered-landing-2027-01-01.md"""
import hashlib,json,os,re,shutil,subprocess,sys,tempfile
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def sha(p):return hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def copy(a,b,paths):
    for p in paths:os.makedirs(os.path.dirname(b+p),exist_ok=True);shutil.copyfile(a+p,b+p)
def nowhere(folder,paths,live=L):
    """🕳️ Relative imports of these files that find nothing: a file of the stage is looked for in the folder alone, any other on live."""
    out=[]
    for p in paths:
        if os.path.isfile(folder+p) and p.endswith((".ts",".mts",".mjs",".tsx")):
            for x in re.findall(r"""(?:\bfrom\s*|\bimport\s*\(?\s*)["'](\.\.?/[^"']+)["']""",open(folder+p,encoding="utf8").read()):
                q=os.path.normpath(os.path.join(os.path.dirname(p),x))
                if not os.path.lexists((folder if q in paths else live)+q):out.append((p[-60:],x[-60:]))
    return out
def main(joint,name):
    d=json.load(open(S+joint+"/stage.json",encoding="utf8"));b=d["bases"];tree=S+joint+"/tree/";new=[p for p in b if b[p] is None];old=[p for p in b if b[p]];assert not d.get("deletes")
    if [p for p,h in b.items() if sha(L+p)!=h]:print("live has moved under the joint stage");return 1
    for n,files,away,what in((name+"-1-stage",old,[],"the old texts"),(name+"-2-stage",[],new,"the new files away")):
        assert not os.path.exists(S+n);os.makedirs(S+n+"/tree");copy(L,S+n+"/tree/",files);json.dump({"version":1,"id":n[:-6],"lane":"agent","title":f"Way back of {joint[:-6]}: {what}","after":[],"deletes":away,"bases":{p:sha(tree+p) for p in files+away}},open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);subprocess.run([sys.executable,"-I",T+"/held.py","--hold",n[:-6],"the way back; only by the coordinating session's word"],capture_output=True)
    with tempfile.TemporaryDirectory() as c:
        c+="/";copy(L,c,old);ok=True
        for what,do in(("today",lambda:None),("forward 1",lambda:copy(tree,c,new)),("forward 2",lambda:copy(tree,c,old)),("back 1",lambda:copy(S+name+"-1-stage/tree/",c,old)),("back 2",lambda:[os.remove(c+p) for p in new])):do();bad=nowhere(c,b);ok&=not bad;print(what,"| imports that lead nowhere:",bad[:3] or 0)
        same=all(sha(c+p)==h for p,h in b.items());print(len(new),"new,",len(old),"changed | today's text in all:",same);return 0 if ok and same else 1
if __name__=="__main__":sys.exit(main(*sys.argv[1:]) if len(sys.argv)==3 else __doc__)
