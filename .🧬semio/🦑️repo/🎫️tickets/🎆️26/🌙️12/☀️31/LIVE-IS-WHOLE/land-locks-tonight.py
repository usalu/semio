"""🌙️ Lands the lock watcher's results in groups of 40 in the night to 1 January, by land-offers.py, which holds the conditions of the coordinating session (00:30 to 05:00, fewer than 200 working-tree files waiting on g1-m15, m18 and m21, Cargo asked right before). Each group waits its turn through hub-calm.py. Rests three minutes between groups. Ends at 05:00, when nothing is left, at the file 🗑️generated/locks-tonight-stop, or at once when a group ends otherwise than expected. Usage, from the checkout root: python3 -I land-locks-tonight.py"""
import ast,glob,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));C=glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/hub-calm.py")[0];say=lambda *a:print(time.strftime("%T"),*a,flush=True);n=0;skip=[]
start,end=(time.mktime((2027,1,1,h,m,0,0,0,-1)) for h,m in((0,30),(5,0)))
while time.time()<end and not os.path.exists(D+"/🗑️generated/locks-tonight-stop"):
    if time.time()<start:time.sleep(min(60,max(1,start-time.time())));continue
    r=subprocess.run([sys.executable,"-I",C,"run","nice","-n","5",sys.executable,"-I",D+"/land-offers.py",f"locks-tonight-{n+1}-stage","--not="+",".join(skip)],capture_output=True,text=True);t=(r.stdout+r.stderr).strip()
    if "nothing landed: " in t:say(t.split("\n")[-1]);time.sleep(180);continue
    say(t)
    if " | taking 0" in t:say("nothing is ready");time.sleep(600);continue
    skip+=[x.removesuffix("/Cargo.lock") for l in t.split("\n") if "is not covered:" in l for x in ast.literal_eval(l.split("covered:",1)[1].strip())]
    if r.returncode or "LANDED" not in t:sys.exit("STOPPED, a person should look")
    n+=1;time.sleep(180)
say("ended after",n,"groups")
