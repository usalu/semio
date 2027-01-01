"""🌙️ Lands the lock watcher's results in groups of 10 (a longer question to the machines is cut off at 4 MB and own-texts.py then judges by an old list, found 1 January, 02:34) in the night to 1 January, by land-offers.py, which holds the conditions of the coordinating session (00:30 to 05:00, fewer than 200 working-tree files waiting on g1-m15, m18 and m21, Cargo asked right before). Each group waits its turn through hub-calm.py. Begins only once `🗑️generated/locks-word` holds the word of fast-landings that step 4 is on every Mac but g1-m11, from 03:02 on, the last group begun by 04:40, with a look after the first (coordinating session, 02:52): the loop then sets 🗑️generated/locks-hold itself. Rests one minute between groups. Ends at 04:40, when nothing is left, at the file 🗑️generated/locks-tonight-stop, or at once when a group ends otherwise than expected. Usage, from the checkout root: python3 -I land-locks-tonight.py"""
import ast,glob,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));C=glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/hub-calm.py")[0];say=lambda *a:print(time.strftime("%T"),*a,flush=True);n=0;KEEP=D+"/🗑️generated/locks-skip.txt";skip=open(KEEP,encoding="utf8").read().split("\n") if os.path.isfile(KEEP) else [];skip=[x for x in skip if x]
start,end=(time.mktime((2027,1,1,h,m,0,0,0,-1)) for h,m in((3,2),(4,40)))
while time.time()<end and not os.path.exists(D+"/🗑️generated/locks-tonight-stop"):
    if time.time()<start:time.sleep(min(60,max(1,start-time.time())));continue
    if not os.path.isfile(D+"/🗑️generated/locks-word"):time.sleep(30);continue
    r=subprocess.run([sys.executable,"-I",C,"run","nice","-n","5",sys.executable,"-I",D+"/land-offers.py",f"locks-tonight-{n+1}-stage","--most=10","--not="+",".join(skip)],capture_output=True,text=True);t=(r.stdout+r.stderr).strip()
    if "files of the working tree wait on a slow Mac" in t or "publishes in" in t:say(t.split("\n")[-1]);sys.exit("STOPPED for the night: a slow Mac is behind")
    if "nothing landed: " in t:say(t.split("\n")[-1]);time.sleep(30 if "held by" in t else 120);continue
    say(t)
    if " | taking 0" in t:say("nothing is ready");time.sleep(600);continue
    skip+=[x.removesuffix("/Cargo.lock") for l in t.split("\n") if "is not covered:" in l for x in ast.literal_eval(l.split("covered:",1)[1].strip())]
    open(KEEP,"w",encoding="utf8").write("\n".join(sorted(set(skip))))
    if not r.returncode and "LANDED" not in t and "LEFT OUT" in t:time.sleep(180);continue
    if r.returncode or "LANDED" not in t:sys.exit("STOPPED, a person should look")
    n+=1
    if n==1:open(D+"/🗑️generated/locks-hold","w").write("look after the first group")
    time.sleep(60)
say("ended after",n,"groups")
