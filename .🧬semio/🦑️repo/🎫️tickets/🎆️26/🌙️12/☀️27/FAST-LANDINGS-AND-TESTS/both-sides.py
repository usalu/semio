#!/usr/bin/env python3
"""⚖️ both-sides.py <stage> <test file>...: runs the named tests with the stage over live and once more on live's own text, one after the other in the light line, and names every red case of each side. "Green" means: nothing red that is not red in the same way on live without the stage, shown by a run (coordinating session, 2 January 2027, 04:16). Exit 0: that holds.
@see light-keeper.py"""
import json,os,re,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");D=S+"light-turns/"
def own(log,tests):
    """🧾️ The lines of the named files alone: the line may put several stages into one turn, and another's red is none of ours (2 January 2027, 09:42). Each file's result line comes first, its red cases behind it."""
    out=[];mine=False
    for l in log.split("\n"):
        m=re.match(r"\[check\] exit \d+,\s+\d+ pass.*? fail (.+)$",l)
        if m:mine=m[1].strip() in tests
        if mine and (m or l.startswith("(fail) ")):out.append(l)
    return "\n".join(out)
def cases(log):
    """🔴️ The red cases of a run's log by name, without their times; and how many passed."""
    return {re.sub(r"\s*\[[\d.]+m?s\]$","",l[7:]).strip() for l in log.split("\n") if l.startswith("(fail) ")}|{"FILE WITHOUT A PASSED CASE: "+p for p in re.findall(r"^\[check\] exit [1-9]\d*,\s+0 pass.*? fail (.+)$",log,re.M)},sum(map(int,re.findall(r"^\[check\] exit \d+,\s+(\d+) pass",log,re.M)))
def worse(with_,live):return sorted(with_-live)
def test():
    a="[check] exit 1,  19 pass 1 fail x\n(fail) hands over [0.67ms]\n(fail) b [1.2s]\n";assert cases(a)==({"hands over","b"},19) and worse({"a","b"},{"b"})==["a"] and worse(set(),{"b"})==[] and cases("[check] exit 1,  0 pass 1 fail a/b.ts\n")[0]=={"FILE WITHOUT A PASSED CASE: a/b.ts"};x="[check] exit 1,  19 pass 1 fail a.ts\n(fail) ours [1ms]\n[check] exit 1,  5 pass 2 fail b.ts\n(fail) foreign [2ms]";assert cases(own(x,["a.ts"]))==({"ours"},19) and cases(own(x,["b.ts"]))==({"foreign"},5) and cases(own(x,["c.ts"]))==(set(),0);print("all good")
def run(stage,tests):
    r=subprocess.run([sys.executable,"-I",T+"/light-keeper.py","add",stage,"--memory","1024",*tests],capture_output=True,text=True).stdout;i=re.search(r"(?:taken|there already:|still under way:) (\S+)",r);assert i,r
    with open(D+"quiet-pass","a",encoding="utf8") as f:f.write(stage+" # both-sides.py\n")
    subprocess.run([sys.executable,"-I",T+"/light-keeper.py","keep"]);j=D+"jobs/"+i[1];end=time.time()+21600
    while not os.path.exists(j+".result") and time.time()<end:time.sleep(4)
    if not os.path.exists(j+".result"):return None,0,"no result in six hours"
    t=json.load(open(j+".json",encoding="utf8")).get("turn");log=open(D+"shared/"+t+".log",encoding="utf8",errors="replace").read();return *cases(own(log,tests)),next((l for l in reversed(log.split("\n")) if l.startswith("OFFICIAL")),"no verdict")
def main(stage,tests):
    d=json.load(open(S+stage+"/stage.json",encoding="utf8"));o=stage.removesuffix("-stage") if hasattr(str,"removesuffix") else stage[:-6];o+="-live-side-CHECK-ONLY-stage";shutil.rmtree(S+o,ignore_errors=True)
    old=[p for p,h in d["bases"].items() if h is not None];assert old,"only new files: live has no side of its own"
    for p in old:os.makedirs(os.path.dirname(S+o+"/tree/"+p),exist_ok=True);shutil.copyfile(L+p,S+o+"/tree/"+p)
    json.dump({"version":1,"id":o[:-6],"lane":"agent","title":"live's own text, CHECK ONLY","after":[],"deletes":[],"bases":{p:d["bases"][p] for p in old}},open(S+o+"/stage.json","w",encoding="utf8"),ensure_ascii=False)
    a=run(stage,tests);print("WITH THE STAGE:",a[1],"pass |",a[2][:60],"| red:",*(sorted(a[0] or []) or ["none"]),sep="\n  ")
    if a[0]==set() and a[1] and not os.environ.get("BOTH"):print("GREEN: nothing is red with the stage, so live alone need not run (BOTH=1 runs it to see what the stage mends)");return 0
    if a[0] is None:print("NOT SHOWN: the line has not run it");return 2
    there=[t for t in tests if os.path.isfile(L+t)]
    if not there:print("NOT SHOWN: live has none of these tests, and with the stage something is red");return 1
    b=run(o,there);print("LIVE ALONE:",b[1],"pass |",b[2][:60],"| red:",*(sorted(b[0] or []) or ["none"]),sep="\n  ")
    if a[0] is None or b[0] is None or not a[1]:print("NOT SHOWN");return 2
    w=worse(a[0],b[0]);print("GREEN: nothing red that live has not" if not w else "WORSE THAN LIVE: "+"; ".join(w),"| the stage mends:",*(sorted(b[0]-a[0]) or ["nothing of these tests"]));return 1 if w else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1],sys.argv[2:]) if len(sys.argv)>2 else __doc__)
