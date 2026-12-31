"""📥️ Lands a stage of bring-absent.py on the coordinating session's word (31 December, 19:05): the stage has the sum that was agreed; every new file is read again on its machine right before and is still the stage's text; every base is still live's (a new file that is on live already with the same text is fine); then apply-stage.py --write, and live is compared. Usage, from the checkout root: python3 -I land-named-crates.py <stage> <sum> <text in the path>=<machine>…"""
import glob,hashlib,importlib.util as iu,json,os,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
name,want=sys.argv[1:3];OF=[a.rsplit("=",1) for a in sys.argv[3:]];S=os.path.expanduser("~/.local/share/semio/")+name;sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;say=lambda *a:print(time.strftime("%T"),*a,flush=True)
got=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/stage-sum.py")[0],name],capture_output=True,text=True).stdout.split()[0]
if got!=want:sys.exit("another sum: "+got)
B=json.load(open(S+"/stage.json"))["bases"];bad=[p for p,b in B.items() if sha(p)!=b and not(b is None and sha(p)==sha(S+"/tree/"+p))]
if bad:sys.exit("live has moved: "+str([p[-80:] for p in bad]))
for x,M in OF:
    P=[p for p,b in B.items() if b is None and x in p]
    for t in range(6):
        r=m.read(M,P,timeout=40)
        if r:break
        time.sleep(8)
    else:sys.exit(M+" gives no clean answer")
    other=[p[-80:] for p in P if r[p].get("sha256")!=sha(S+"/tree/"+p)]
    if other:sys.exit(f"{M} holds another text now: {other}")
    say(M,len(P),"files read again, the same")
r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],name,"--write"],capture_output=True,text=True);print((r.stdout+r.stderr).strip()[-900:]);left=[p[-80:] for p in B if sha(p)!=sha(S+"/tree/"+p)];say("apply-stage.py exit",r.returncode,"| not the stage's text on live:",left);sys.exit(1 if left else 0)
