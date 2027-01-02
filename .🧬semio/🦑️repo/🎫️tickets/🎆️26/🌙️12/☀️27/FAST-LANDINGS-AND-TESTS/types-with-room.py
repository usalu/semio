#!/usr/bin/env python3
"""📐️ types-with-room.py <GB available> <stage>: the types of one stage in the way and under the lock of types-small.sh, but without its question for a calm hub: begun only when the hub has that much memory available and its pressure is normal, three looks ten seconds apart (coordinating session, 2 January 2027, 03:53: 7 GB for the shell's 3 GB check). Once it runs its own memory bound holds it.
@see night-row.py, types-small.sh"""
import importlib.util,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("row",T+"/night-row.py");row=importlib.util.module_from_spec(s);s.loader.exec_module(row)
def main(gb,stage):
    if not os.environ.get("HUB_PLACE"):os.environ["HUB_PLACE"]="1";os.execv(sys.executable,[sys.executable,"-I",T+"/hub-place.py","run","fast-landings","full types of "+stage,"18","--",sys.executable,"-I","-u",os.path.abspath(__file__),str(gb),stage])
    said=0;good=0
    while good<3:
        w=row.tight(gb);good=0 if w else good+1
        if w and time.time()-said>900:row.say("waits for room:",w);said=time.time()
        if good<3:
            if not os.environ.get("TYPES_NOW") and time.strftime("%H:%M")>"07:30" and time.strftime("%H")<"09":row.say("NOT CHECKED by 7:30");return 6
            time.sleep(10)
    row.say("begins",stage);out=T+"/🗑️generated/types7-"+stage+".out"
    with open(out,"w") as f:r=subprocess.run(["/usr/bin/lockf","-k",os.path.expanduser("~/.local/share/semio/hub-slots/types7-small.lock"),"/bin/zsh",T+"/types-row.sh",stage],stdout=f,stderr=subprocess.STDOUT,env={**os.environ,"TYPES7_ALONE":"1","TYPES7_COPY":"turn-7","TYPES7_MEMORY":"3072","TYPES7_HEAP":"2300"}).returncode
    row.say("exit",r);print("\n".join(l[:330] for l in open(out,errors="replace").read().split("\n")[-22:]));return r
if __name__=="__main__":sys.exit(main(float(sys.argv[1]),sys.argv[2]) if len(sys.argv)==3 else __doc__)
