"""🚑️ Makes a workspace load again in one go, under the standing word of the coordinating session (31 December, 19:05): bring-absent.py collects the missing manifests (and the one file without which Cargo refuses a crate), the author's bytes, five minutes quiet; Cargo judges the workspace over it and makes its lock; check-locks.py must say OK for the lock; land-named-crates.py reads each file again on its machine and lands. If something was too young, has moved, or a further crate is named, again after a minute, up to <minutes>. Any stop over a machine's own text ends the run. Usage, from the checkout root: python3 -I bring-and-land.py <stage> <minutes> <workspace> <text in the path>=<machine>…"""
import glob,json,os,shutil,subprocess,sys,time
name,limit,W,OF=sys.argv[1],time.time()+60*float(sys.argv[2]),sys.argv[3],sys.argv[4:];D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser("~/.local/share/semio/");say=lambda *a:print(time.strftime("%T"),*a,flush=True)
run=lambda *a:subprocess.run([sys.executable,"-I",*a],capture_output=True,text=True)
while time.time()<limit:
    r=run(D+"/bring-absent.py",name,W,*OF);out=(r.stdout+r.stderr).strip();say("collected:",out[-1500:])
    B=json.load(open(H+name+"/stage.json"))["bases"] if os.path.exists(H+name+"/stage.json") else {}
    if r.returncode or f"{W[-50:]} fits" not in out:time.sleep(60);continue
    if not B:say("nothing is missing and the lock fits");sys.exit(0)
    L=W+"/Cargo.lock"
    if L in B:
        T=H+name.removesuffix("-stage")+"-lock-CHECK-ONLY-stage";shutil.rmtree(T,ignore_errors=True);os.makedirs(T+"/tree/"+W);shutil.copyfile(H+name+"/tree/"+L,T+"/tree/"+L);json.dump({"version":1,"id":"check","lane":"agent","title":"check","after":[],"deletes":[],"bases":{L:B[L]}},open(T+"/stage.json","w"))
        c=run(D+"/check-locks.py",os.path.basename(T)).stdout.strip().split("\n")[-1];say(c)
        if not c.endswith("| OK"):sys.exit("the lock goes to the coordinating session")
    s=run(glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/stage-sum.py")[0],name).stdout.split()[0];say("sum",s,len(B),"files")
    r=run(D+"/land-named-crates.py",name,s,*[a for a in OF if any(a.rsplit("=",1)[0] in p and b is None for p,b in B.items())]);out=(r.stdout+r.stderr).strip();say(out[-1400:])
    if not r.returncode:say("LANDED",len(B),"files:",", ".join(p[-75:] for p in B));sys.exit(0)
    if "STOP: a machine holds" in out:sys.exit("a machine holds a text of its own, not gone past")
    time.sleep(20)
say("time is over");sys.exit(3)
