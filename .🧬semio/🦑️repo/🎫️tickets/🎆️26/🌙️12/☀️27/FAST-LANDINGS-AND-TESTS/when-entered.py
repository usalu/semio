#!/usr/bin/env python3
"""📥️ when-entered.py <row.json> <stage> <look> <opens> <proof> [front]: waits until the coordinating session has entered the stage's present sum in its approved.txt, writes that down in the stage and puts it into the row, at the end or in front. Ends with exit 1 after four hours."""
import json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));run=lambda *c:subprocess.run([sys.executable,"-I",*c],capture_output=True,text=True,cwd=T)
def main(row,stage,look,opens,proof,front):
    end=time.time()+14400
    while run("approved.py",stage).returncode:
        if time.time()>end:print("NOT ENTERED in four hours:",stage);return 1
        time.sleep(5)
    x=run("stage-sum.py",stage).stdout.split(" ")[0];run("who-stands-for-it.py","approve",stage,"coordinating session, "+time.strftime("%-d %B %Y")+", entered in its approved.txt, "+x[:16])
    q=[r for r in json.load(open(T+"/"+row,encoding="utf8")) if r["stage"]!=stage];e={"stage":stage,"sum":x,"look":look,"opens":opens,"proof":proof,"needs":[]};q=[e]+q if front else q+[e]
    json.dump(q,open(T+"/"+row+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(T+"/"+row+".n",T+"/"+row);print("in the row",time.strftime("%T"),stage,x[:16]);return 0
if __name__=="__main__":sys.exit(main(*sys.argv[1:6],"front" in sys.argv[6:]) if len(sys.argv)>5 else __doc__)
