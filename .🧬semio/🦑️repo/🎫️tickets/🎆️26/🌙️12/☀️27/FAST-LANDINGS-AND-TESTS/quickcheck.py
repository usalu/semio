#!/usr/bin/env python3
"""🏎️ quickcheck.py <stage>...: `repo stage quickcheck` from the packed tool over a copy of each stage without our own fields, beside the types of types-with-room.py: on 2 January 2027 it found two type errors in tests (TS2352, TS2769) that the larger check had called clean. Exit 0: every one answers.
@see commands-answer.py"""
import importlib.util,json,os,re,shutil,sys,tempfile,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("c",T+"/commands-answer.py");c=importlib.util.module_from_spec(s);s.loader.exec_module(c)
CARRIER=os.environ.get("QUICK_CARRIER","mesh-reads-way-back-stage")
def one(n):
    """🔬️ One stage; a stage of product code alone changes nothing in the packed tool, so a held tool stage lends the packed copy its place, and only the named folder is checked."""
    d=tempfile.mkdtemp(prefix="quick-")
    try:
        shutil.copytree(c.S+n+"/tree",d+"/tree");j=c.clean(json.load(open(c.S+n+"/stage.json",encoding="utf8")));json.dump(j,open(d+"/stage.json","w",encoding="utf8"),ensure_ascii=False)
        t=c.call(n if "/🦑️repo/" in "".join(j["bases"]) else CARRIER,"stage","quickcheck "+d+" --language=en");v=c.verdict(t);print(time.strftime("%T"),n,"|",v,*[l[-420:] for l in t.split("\n") if re.search(r": TS\d+:|Own files only: \d",l)],sep="\n   ",flush=True);return v=="answers"
    finally:shutil.rmtree(d,ignore_errors=True)
if __name__=="__main__":sys.exit(0 if all([one(n) for n in sys.argv[1:]]) else 1) if sys.argv[1:] else print(__doc__)
