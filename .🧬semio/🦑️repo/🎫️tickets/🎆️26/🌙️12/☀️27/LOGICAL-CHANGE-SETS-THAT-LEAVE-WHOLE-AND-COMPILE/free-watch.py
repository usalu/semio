"""🕊️ The bridge until the new sync program runs (takes the place of relief.py; terms of the main session of 30 December, 19:10). A round visits ONE sending machine: the named order first, then the slowest whose publish step takes over 30 s. It refreshes the saved copy (all folders of two days once in 20 hours, else those touched within six hours), sorts what the machine works on again, looks at the new files there once more and builds stages (release-new.py: paths nobody ever sent, unchanged, quiet for 30 minutes, imports whole, no key, not ignored, at most 1 MiB). It lands them itself, at most 100 files a visit (300 in stages of 100 where over 300 wait), when stage-reach.py says 0 and only through apply-stage.py without any flag but --write: a STOP is written down for the main session and never tried again. Every landing gets a line in the coordinator's log. The machine first has to take its files in (about 20 minutes; until then it goes on touching their contents in the store). If its publish step is not shorter in two rounds after that, the machine is left alone and named. waiting-new.tsv keeps how many new files wait for over 30 minutes, by machine. Nothing happens with under 30 GiB free or a load over 110. Edits, held folders and larger files are never landed here.
Usage: python3 -u -B -I free-watch.py <hours> [m21,m18,…] [--no-landing] [--only]   With --only no other machine than the named ones, one visit every half hour in turns, and none while the publish times stand 15 % or more above the evening's baseline (last "middle change" of publish-alarm.out, not older than 25 minutes; without such a line no visit)."""
import glob,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__))+"/";L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";O="/Users/Shared/semio-store/v1/origins/g1-";P=glob.glob(C+"../../☀️17/SATURATE-WORK-FLEET*/")[0];DAY=P+time.strftime("coordinator-day-%Y-%m-%d.md");ALL=["m21","m18","m10","m15","m03","m07"]
A=[a for a in sys.argv[1:] if not a.startswith("--")];end=time.time()+3600*float(A[0]);first=A[1].split(",") if len(A)>1 else [];lands="--no-landing" not in sys.argv;seen={};left={};watch={}
say=lambda *w:print(time.strftime("%d %H:%M:%S"),*w,flush=True)
def run(f,*a,limit=1800):
    try:r=subprocess.run([*([] if os.path.basename(f) in("slow-copy.py","still-same.py") else ["nice","-n","14"]),sys.executable,"-B","-I",f,*a],cwd=R,capture_output=True,text=True,timeout=limit);return r.returncode,(r.stdout+r.stderr).strip()
    except subprocess.TimeoutExpired:return 99,"over the time limit"
def rounds(m):return [(time.mktime(time.strptime(time.strftime("%Y-%m-")+a[0],"%Y-%m-%d %H:%M:%S")),float(a[3])) for a in (l.split("\t") for l in open(C+"rounds-evening.tsv")) if a[1]==m]
def publish(m):
    try:return json.load(open(O+m+"/activity.json"))["stages"].get("publish",0)/1000
    except(OSError,ValueError,KeyError):return 0
def quick():
    """🚦️ Whether the last reading of publish-alarm.py allows a visit."""
    f=C+"🗑️generated/publish-alarm.out"
    try:l=[x for x in open(f,encoding="utf8") if "middle change" in x][-1]
    except(OSError,IndexError):return False
    return time.time()-os.path.getmtime(f)<1500 and int(re.search(r"middle change ([+-]?\d+)",l)[1])<15
def calm():
    """🤫️ Waits while the main session's mark file lies there."""
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")):time.sleep(10)
def judge():
    for m,(at,before,names) in list(watch.items()):
        t=[]
        for D in names:
            for p in json.load(open(L+D+"/stage.json"))["bases"]:
                k=hashlib.sha256(open(L+D+"/tree/"+p,"rb").read()).hexdigest()
                try:t.append(os.stat(f"/Users/Shared/semio-store/v1/blobs/{k[:2]}/{k}").st_mtime)
                except OSError:pass
        free=max(t+[at])
        if time.time()-free<300 and time.time()-at<5400:continue
        after=[p for t,p in rounds(m) if t>free+30][:3]
        if len(after)<3:continue
        after=after[1:];say(m,f"publish before {before:.0f} s, after {after[0]:.0f} and {after[1]:.0f} s; it let go of the files {(free-at)/60:.0f} min after the landing");del watch[m]
        if min(after)>.9*before:left[m]="not shorter after two rounds";say("TELL",m,"is left alone:",left[m])
def visit(m):
    calm()
    for D in glob.glob(L+m+"-free-*-stage"):
        if not glob.glob(D+"-rollback-*"):os.rename(D,D[:-6]+"-OLD-"+time.strftime("%H%M%S"))
    t=time.time();F=L+"full-looks.json";full=json.load(open(F)) if os.path.isfile(F) else {};whole=t-full.get(m,0)>72000;back=min(2880,max(180,(t-os.path.getmtime(L+m+"-unsent.sqlite"))/60+120));code,out=run(C+"slow-copy.py",m,str(int(back)),"2" if whole else "0.25")
    if code or " END " not in out:return say(m,"copy failed:",out[-160:])
    if whole:full[m]=t;json.dump(full,open(F,"w"))
    code,out=run(C+"publish-reasons.py",m,"30");rows=[re.sub(r" \| .*","",l).strip() for l in out.split("\n") if re.match(r"\s*\d+ R",l)];say(m,f"publish {publish(m):.0f} s | worked on again:",", ".join(rows) or "nothing","| full copy" if whole else "| short copy",round(time.time()-t),"s")
    W=json.load(open(L+m+"-reasons.json"));N=[p for r,v in W.items() if r.startswith("R1 new") for p in v];d=sqlite3.connect(f"file:{L}{m}-unsent.sqlite?mode=ro",uri=True,timeout=60);old=sum((d.execute("select mtime_ms from files where path=?",(p,)).fetchone() or [9e15])[0]/1000<time.time()-1800 for p in N)
    with open(C+"waiting-new.tsv","a") as h:h.write(f"{time.strftime('%d %H:%M')}\t{m}\t{old}\t{publish(m):.0f}\n")
    if code or not N:return
    code,out=run(C+"still-same.py",m,"R1 new")
    if code:return say(m,"look failed:",out[-160:])
    code,out=run(C+"release-new.py",m);[say(m,l) for l in out.split("\n")[:1]]
    if code:return say(m,"building failed:",out[-200:])
    total=0
    for name,n in re.findall(r"STAGE (\S+) (\d+) files",out):
        n=int(n)
        if not lands or total+n>(300 if len(N)>300 else 100):say(m,name,n,"files wait for the next visit" if lands else "built");continue
        calm();code,o=run(P+"stage-reach.py",name)
        if code:say("TELL",name,"stage-reach",code,o[-200:]);continue
        before=sorted(p for _,p in rounds(m)[-3:]);code,o=run(P+"apply-stage.py",name,"--write")
        if code or not glob.glob(L+name+"-rollback-*"):say("TELL",name,"apply-stage",code,o[-260:]);continue
        total+=n;watch[m]=(time.time(),before[len(before)//2] if before else publish(m),(watch[m][2] if m in watch else [])+[name]);say("LANDED",name,n,"files")
        with open(DAY,"a",encoding="utf8") as h:h.write(f"- {time.strftime('%H:%M')} LANDED by the relief routine: {name} ({n} new files of g1-{m} that git's history held back; stage-reach and apply-stage without a stop; tests, types not run).\n")
if __name__=="__main__":
    while time.time()<end:
        calm();t=time.time();judge();only="--only" in sys.argv;due=(sorted(first,key=lambda m:seen.get(m,0))[:1] if quick() and time.time()-max(seen.values(),default=0)>=1800 else []) if only else [m for m in first if m not in seen] or sorted((m for m in ALL if m not in left and m not in watch and publish(m)>30 and time.time()-seen.get(m,0)>1200),key=lambda m:-publish(m))
        if due and shutil.disk_usage("/").free>>30>=30 and os.getloadavg()[0]<=110:
            m=due[0];seen[m]=time.time()
            try:visit(m)
            except Exception as e:say("TELL",m,"FAILED",repr(e)[:200])
        time.sleep(max(20,300-(time.time()-t)))
