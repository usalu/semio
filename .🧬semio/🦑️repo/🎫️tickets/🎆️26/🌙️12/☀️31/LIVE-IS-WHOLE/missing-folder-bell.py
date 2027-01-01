"""🔔️ Rings (ends) as soon as live names a folder without a manifest that it did not name at the start; a new one must still be missing 90 seconds later, so that a set on its way does not ring. Says at the start what is missing already. Reads only. Usage, from the checkout root: python3 -I missing-folder-bell.py [hours, 10]"""
import os,subprocess,sys,time
P=os.path.dirname(os.path.abspath(__file__))+"/named-folders-without-manifest.py"
def look():
    o=subprocess.run(["nice","-n","19",sys.executable,"-I",P],capture_output=True,text=True).stdout.split("\n");return {l.split(" <- ")[0]:l for l in o if " <- " in l} if o and "manifests;" in o[0] else None
end=time.time()+3600*float(sys.argv[1] if len(sys.argv)>1 else 10);known=look();print(time.strftime("%T"),"watching; missing now:",*(known or ["nothing" if known=={} else "NOT KNOWN"]),sep="\n  ",flush=True);known=known or {}
while time.time()<end:
    time.sleep(150);n=look()
    if n is None:continue
    if set(n)-set(known):
        time.sleep(90);n=look() or {};new=set(n)-set(known)
        if new:print(time.strftime("%T"),"MISSING NOW:",*(n[x] for x in sorted(new)),sep="\n  ");sys.exit()
    known={k:v for k,v in known.items() if k in n}
