"""🧩️ What a whole command that has to wait does while only a part of the texts is there and the list is already FULL: the real `capacity run` of `real-command.py` in the copy turn-9, once with everything, once with nothing but the full list, and once without each program file in turn (a new one missing, a changed one with its text from before; then 24 mixtures by chance; without the new trampoline the stand-in door behaves like today's). Right is: it runs exactly once, ends with its own 7, leaves nothing behind, and either waits in place or goes outside exactly once. At the end the whole stage with the empty list lies there again. With --warden nine states in which the memory warden holds just when there is room. With --steps only the states between the steps of the landing. usage, from the checkout root: python3 -I outside/half-commands.py [--steps|--warden]"""
import json,os,random,re,shutil,subprocess,sys,time
O=os.path.dirname(os.path.abspath(__file__))+"/";H=os.path.expanduser("~/.local/share/semio/");M=H+"bounded-mirrors/turn-9/";J=H+"wait-outside-joint-CHECK-ONLY-stage";AWAY=M+".ts/away/";os.makedirs(AWAY,exist_ok=True)
bases=json.load(open(J+"/stage.json"))["bases"];files=[p for p in bases if "🧪️tests" not in p];LIST=next(p for p in files if p.endswith("🎫️gate/🚶️outside/🔣️.json"));TRAMPOLINE=next(p for p in files if "🚦️trampoline" in p)
def lay(there):
    for n,p in enumerate(files):
        if p in there:os.makedirs(os.path.dirname(M+p),exist_ok=True);shutil.copyfile(O+"policy-filled.json" if p==LIST else J+"/tree/"+p,M+p)
        elif bases[p]:shutil.copyfile(J+"/base/"+bases[p],M+p)
        elif os.path.exists(M+p):os.replace(M+p,AWAY+str(n))
random.seed(20270101);short=lambda p:p.split("🏗️build/")[-1];states=[("everything",set(files)),("only the full list",{LIST})]+[("without "+short(p),set(files)-{p}) for p in files]+[(f"mixture {n}: without "+", ".join(short(p) for p in files if p not in there),there) for n,there in enumerate({p for p in files if p==LIST or random.random()<.7} for _ in range(24))];bad=0
OUT={p for p in files if "🚶️outside/" in p}
if "--steps" in sys.argv:states=[("STEPS: the folders of waiting outside old (step 1 of the landing), all else new",set(files)-OUT|{LIST}),("STEPS: the folders new, all else old",set(OUT)),("STEPS: the small program old, all else new",{p for p in files if not p.endswith("📜️script.ts")}),("STEPS: gate and restart new, all else old",{p for p in files if p.endswith(("🎫️gate/🟦️.ts","🔄️restart/🟦️.ts"))}|{LIST}),("STEPS: only the gate old",{p for p in files if not p.endswith("🎫️gate/🟦️.ts")})]
guarded="--warden" in sys.argv
if guarded:
    mixed=[{p for p in files if p==LIST or random.random()<.7} for _ in range(3)];states=[("everything",set(files)),("only the full list",{LIST}),("the state of today: step 1 on live, all else new",set(files)-OUT|{LIST}),("the folders new, all else old",set(OUT)),("the small program of step 1, all else new",{p for p in files if not p.endswith("📜️script.ts")}),("only the gate old",{p for p in files if not p.endswith("🎫️gate/🟦️.ts")})]+[(f"mixture {n}: without "+", ".join(short(p) for p in files if p not in there),there) for n,there in enumerate(mixed)]
try:
    for name,there in states:
        lay(there);r=subprocess.run([sys.executable,"-I",O+"real-command.py",*(["--warden"] if guarded else [])],capture_output=True,text=True,errors="replace",env={**os.environ,"WAIT_SECONDS":"45","OLD_DOOR":"0" if TRAMPOLINE in there else "1"}).stdout
        end=next((l for l in r.splitlines() if l.startswith("exit")),"no end");went=r.count("its programs end now");ok=end=="exit 7 | ran 1 time(s) | queue 0 grants 0" and went<=1 and (not guarded or "WHILE THE WARDEN HOLDS: granted 0 ran 0 ended False waiting 1" in r);bad+=not ok
        print("right" if ok else "WRONG","|",name,"|",end,"| went outside",went,"time(s)","| held by the warden" if guarded and ok else "",flush=True)
        if not ok:print("   ",r[-900:].replace("\n","\n    "),flush=True)
finally:lay(set(files));shutil.copyfile(O+"policy.json",M+LIST)
print(len(states),"states,",bad,"wrong")
