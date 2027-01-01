#!/usr/bin/env python3
"""🗣️ commands-answer.py <stage>[,<stage>…] | --test: runs one real, harmless call each of `repo land` and `repo stage` from the PACKED tool with the stages laid in: `land change status` and `stage quickcheck` of the first stage itself (reads only, no copy). Exit 0: both gave a real answer; 1: one did not load, refused or found a fault; 2: cannot be judged (the stage brings files the packed copy does not hold yet). before-go.py runs it for every stage that changes a packed file, so the step hangs on the script and not on memory.
@see packed-command.py"""
import json,os,re,shutil,subprocess,sys,tempfile
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/")
def verdict(text,between=0):
    """⚖️ Only an answer with exit 0 counts: a refusal shows that the module loads, not that the command works. One exception, never silent: `repo stage` has checked and counts exactly as many new type errors as the first of two steps names itself (`"typeErrorsUntilNextStep": 3`), in files nobody loads before the second."""
    named=re.findall(r"^Own files only: (\d+) new type error",text,re.M)
    if between and named==[str(between)] and re.findall(r"^ENDED (\d+)$",text,re.M)==["1"]:return "answers"
    ends=re.findall(r"^ENDED (\d+)$",text,re.M)
    if "DOES NOT LOAD" in text or not ends:return "NOT JUDGED, new files" if "not in the packed copy" in text else "DOES NOT LOAD"
    return "answers" if ends==["0"] else "REFUSES OR FAILS "+ends[0]
KNOWN=("version","id","lane","title","after","bases","deletes")
def clean(d):
    """🧼️ Only the fields `repo stage` knows; what our own tools write into stage.json besides is none of its business."""
    return {k:v for k,v in d.items() if k in KNOWN}|{"title":str(d.get("title",""))[:190]}
def call(stages,command,words):
    try:r=subprocess.run(["/usr/bin/nice","-n","10",sys.executable,"-I",T+"/packed-command.py","--stage="+stages,"--command="+command,"--words="+words],capture_output=True,text=True,timeout=240)
    except subprocess.TimeoutExpired:return "ENDED 124"
    return r.stdout+r.stderr
def main(stages):
    first=stages.split(",")[0];d=tempfile.mkdtemp(prefix="answer-");worst=0
    try:
        shutil.copytree(S+first+"/tree",d+"/tree");json.dump(clean(json.load(open(S+first+"/stage.json",encoding="utf8"))),open(d+"/stage.json","w",encoding="utf8"),ensure_ascii=False)
        for command,words in (("land","change status --language=en"),("stage","quickcheck "+d+" --language=en")):
            text=call(stages,command,words);between=json.load(open(S+first+"/stage.json",encoding="utf8")).get("typeErrorsUntilNextStep",0) if command=="stage" else 0;v=verdict(text,between);print(*([f"NAME IN THE GO: {between} type errors until the next step"] if between else []),sep="\n");print("repo",command,words.split()[0]+":",v,"" if v=="answers" else "| "+" / ".join(l[:200] for l in text.strip().split("\n")[-3:]));worst=max(worst,0 if v=="answers" else 2 if v.startswith("NOT") else 1)
    finally:shutil.rmtree(d,ignore_errors=True)
    return worst
def test():
    assert verdict("x\nENDED 0")=="answers" and verdict("ENDED 2\nSAYS no").startswith("REFUSES") and verdict("DOES NOT LOAD: x")=="DOES NOT LOAD" and verdict("")=="DOES NOT LOAD" and verdict("not in the packed copy, left out: a\nDOES NOT LOAD: x").startswith("NOT JUDGED") and verdict("ENDED 124")!="answers"
    w="Own files only: 3 new type error(s) in 7 staged file(s)\nENDED 1";assert verdict(w,3)=="answers" and verdict(w)!="answers" and verdict(w,2)!="answers" and verdict(w.replace("ENDED 1","ENDED 2"),3)!="answers"
    c=clean({"title":"a"*300,"ownTextsAllowed":[1],"receiversTried":{},"locksOutdatedToday":{},"bases":{}});assert len(c["title"])==190 and set(c)=={"title","bases"};print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
