#!/usr/bin/env python3
"""🎯️ moved-by-run.py <shared stage> <copy> <seconds since 1970 at which laying began>: when live moved under a SHARED turn, which of its runs that concerns. Each run is judged by what its own test files load, with the rules of copy-still-live.py, so a landing that meets one run no longer spoils the others. Must run while the copy still stands. Prints `[moved] <run id> yes|no` for every run; a run that cannot be judged is `yes`. Usage inside parallel-stage-test.sh | --test"""
import glob,json,os,subprocess,sys,tempfile
H=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/")
def strangers(shared,stage):
    """🧳️ Files that other stages of the same turn brought into the copy: they are not live's, so they say nothing about live moving."""
    tree=lambda s:{os.path.relpath(os.path.join(a,f),s+"/tree") for a,_,fs in os.walk(s+"/tree") for f in fs}
    return tree(shared)-tree(stage)
def verdict(tests,stage,shared,copy,since,run=subprocess.run):
    with tempfile.TemporaryDirectory() as d:
        a=run([sys.executable,"-I",H+"/leaves-the-copy.py","--stage="+shared,copy,*tests],capture_output=True,text=True,env={**os.environ,"LOADED_LIST":d+"/l","LAY":""})
        if a.returncode or not os.path.isfile(d+"/l"):return "yes",(a.stdout+a.stderr)[-200:]
        out=strangers(shared,stage)
        for q in(d+"/l",d+"/l.sure"):
            if os.path.isfile(q):
                keep=[x for x in open(q,encoding="utf8") if x.rstrip("\n") not in out];open(q,"w",encoding="utf8").writelines(keep)
        b=run([sys.executable,"-I",H+"/copy-still-live.py",stage,copy,since,d+"/l"],capture_output=True,text=True);return ("no" if b.returncode==0 else "yes"),b.stdout.strip()[:700]
def own(tests,shared,copy,run=subprocess.run):
    """🔗️ Whether a run loads any file by a link from live itself: its own test files followed alone, by the rules of leaves-the-copy.py. Without a clear answer it counts as yes."""
    a=run([sys.executable,"-I",H+"/leaves-the-copy.py","--stage="+shared,copy,*tests],capture_output=True,text=True,env={**os.environ,"LAY":""});rows=[l for l in a.stdout.split("\n") if l.startswith("[copy] ") and " of them live's" in l]
    return ("no" if a.returncode==0 and rows and all(" 0 of them live's" in l for l in rows) else "yes"),(rows or [(a.stdout+a.stderr)[-200:]])[0][:300]
def copied(shared,copy,turns=S+"light-turns/"):
    """🧾️ `[copied] <run id> yes|no` for every run of a shared turn in which some file was live's."""
    name=os.path.basename(shared.rstrip("/"))
    if not name.startswith("shared-"):return
    for i in json.load(open(turns+"shared/"+name.removesuffix("-CHECK-ONLY-stage")+".json",encoding="utf8"))["jobs"]:
        try:v,why=own(json.load(open(turns+"jobs/"+i+".json",encoding="utf8"))["tests"],shared,copy)
        except (OSError,ValueError) as e:v,why="yes",str(e)
        print("[copied]",i,v,"|",why.replace("\n"," "))
def main(shared,copy,since,turns=S+"light-turns/"):
    name=os.path.basename(shared.rstrip("/"))
    if not name.startswith("shared-"):return
    t=json.load(open(turns+"shared/"+name.removesuffix("-CHECK-ONLY-stage")+".json",encoding="utf8"))
    for i in t["jobs"]:
        j=json.load(open(turns+"jobs/"+i+".json",encoding="utf8"))
        try:v,why=verdict(j["tests"],S+j["stage"],shared,copy,since)
        except (OSError,ValueError) as e:v,why="yes",str(e)
        print("[moved]",i,v,"|",why.replace("\n"," "))
def test():
    class R:
        def __init__(self,c,o=""):self.returncode,self.stdout,self.stderr=c,o,""
    def fake(codes,lay=True):
        def run(a,**k):
            if "leaves" in a[2]:
                if lay:open(k["env"]["LOADED_LIST"],"w").write("x\n")
                return R(codes[0])
            return R(codes[1],"[live] said")
        return run
    assert verdict(["t"],"s","h","c","1",fake([0,0]))==("no","[live] said");assert verdict(["t"],"s","h","c","1",fake([0,1]))[0]=="yes";assert verdict(["t"],"s","h","c","1",fake([1,0]))[0]=="yes","links not judged";assert verdict(["t"],"s","h","c","1",fake([0,0],False))[0]=="yes","no list"
    with tempfile.TemporaryDirectory() as d:
        for q in("shared/tree/own","shared/tree/other","job/tree/own"):os.makedirs(os.path.dirname(f"{d}/{q}"),exist_ok=True);open(f"{d}/{q}","w").close()
        seen=[]
        def run(a,**k):
            if "leaves" in a[2]:open(k["env"]["LOADED_LIST"],"w").write("own\nother\nlive\n");return R(0)
            seen.append(open(a[-1]).read().split());return R(0)
        verdict(["t"],d+"/job",d+"/shared","c","1",run);assert seen==[["own","live"]],seen
    said=lambda c,o:(lambda a,**k:R(c,o));row="[copy] 9 files read, %s of them live's, 0 live texts"
    assert own(["t"],"h","c",said(0,row%0))[0]=="no" and own(["t"],"h","c",said(0,row%3))[0]=="yes" and own(["t"],"h","c",said(1,row%0))[0]=="yes" and own(["t"],"h","c",said(0,""))[0]=="yes","no answer is no proof"
    print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else copied(*sys.argv[2:4]) if len(sys.argv)==4 and sys.argv[1]=="--copied" else main(*sys.argv[1:4]) if len(sys.argv)==4 else sys.exit(__doc__)
