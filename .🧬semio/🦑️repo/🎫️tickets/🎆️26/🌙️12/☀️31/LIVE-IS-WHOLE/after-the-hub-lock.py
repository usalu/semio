"""🔍️ Waits until the hub's lock on live changes, then looks for ten minutes at the size of g1-m17's own one (listing only) and says what it shows: own lines kept and ours added, ours already there, or live's file taken whole. Usage, from the checkout root: python3 -I after-the-hub-lock.py [minutes to wait, 60]"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import json,os,subprocess,sys,time
P="🌎️hub/Cargo.lock";OWN=3016084;was=os.stat(P).st_size;end=time.time()+60*float((sys.argv[1:] or ["60"])[0])
while os.stat(P).st_size==was:
    if time.time()>end:sys.exit("not landed in the time given")
    time.sleep(5)
new=os.stat(P).st_size;print(time.strftime("%T"),"LANDED, live's lock has",new,"bytes, one line more:",new-was,flush=True);last=None
for _ in range(40):
    try:r=json.loads(subprocess.run(["repo","fleet","mesh","call","g1-m17","listing","--json","--language=en","--input="+json.dumps({"dirs":["🌎️hub"]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout);e=next(e for w in r["result"]["rows"] for e in w["entries"] if e[0]=="Cargo.lock")
    except Exception:time.sleep(10);continue
    if e[2:4]!=last:
        last=e[2:4];s=e[2];print(time.strftime("%T"),"g1-m17",s,time.strftime("%d %b %H:%M:%S",time.localtime(e[3]/1000)),"KEPT, ours added" if s==OWN+new-was else "unchanged so far" if s==OWN else "LIVE'S TAKEN WHOLE, own lines set aside" if s==new else "another size: changed by its author or joined otherwise",flush=True)
        if s!=OWN:break
    time.sleep(12)
print(time.strftime("%T"),"end")
