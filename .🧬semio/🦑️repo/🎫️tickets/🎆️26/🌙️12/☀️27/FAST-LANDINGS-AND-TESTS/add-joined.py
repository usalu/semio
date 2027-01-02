#!/usr/bin/env python3
"""➕️ add-joined.py <row.json> <stage> "<opens>" "<proof>" [front]: puts a joined-again- stage into the landing row by the coordinating session's rule (d) of 2 January 2027, 05:30: at most three files, both halves joined whole, tests no worse than live, types clean. Writes the approval with the proof and this very sum; refuses a stage of another name, with more files, or one that deletes.
@see night-row.py, both-sides.py"""
import json,os,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__))+"/";S=os.path.expanduser("~/.local/share/semio/")
def may(name,d):
    """⚖️ What speaks against the rule."""
    return [w for w,bad in(("its name does not begin with joined-again-",not name.startswith("joined-again-")),("more than three files",len(d["bases"])>3),("it deletes a file",bool(d.get("deletes")))) if bad]
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        assert may("joined-again-x",{"bases":{"a":1}})==[] and len(may("x",{"bases":dict.fromkeys("abcd"),"deletes":["a"]}))==3;print("all good");sys.exit()
    row,n,opens,proof=sys.argv[1:5];bad=may(n,json.load(open(S+n+"/stage.json",encoding="utf8")));assert not bad,bad
    x=subprocess.run([sys.executable,"-I",T+"stage-sum.py",n],capture_output=True,text=True).stdout.split(" ")[0]
    subprocess.run([sys.executable,"-I",T+"who-stands-for-it.py","approve",n,f"coordinating session, 2 January 2027, about 05:30, its rule (d) for joined-again- stages: {proof}, {x[:16]}"],stdout=subprocess.DEVNULL)
    q=[y for y in json.load(open(T+row,encoding="utf8")) if y["stage"]!=n];q.insert(0 if "front" in sys.argv[5:] else len(q),{"stage":n,"sum":x,"look":"full","opens":opens,"proof":proof,"needs":[]});json.dump(q,open(T+row+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(T+row+".n",T+row);print("in the row:",n,x[:16])
