"""🗂️ One entry per Mac on the blocker board for own files that the new sync program keeps apart at its first start (`first-start.json` in the Mac's folder of the store: `{"version":1,"sha256":<sum over body>,"body":"{…rows:[[path,sum,bytes,mtimeMs,clockMs],…]}"}`). Checks the sum over the body first; a record that does not fit is named and not used. The entry says in English and German how many files, in which folders, and how to look at them; never one entry per file. A Mac whose body is unchanged gets no second one. Looks every two minutes, changes nothing else. Usage: kept-apart.py <hours> <log> [--origins=<folder>] [--state=<file>] [--board=<program>] [--once]"""
import collections,glob,hashlib,json,os,subprocess,sys,time
A=[a for a in sys.argv[1:] if not a.startswith("--")];opt=lambda n,d:next((a.split("=",1)[1] for a in sys.argv if a.startswith("--"+n+"=")),d);end=time.time()+float(A[0])*3600;LOG=A[1];O=opt("origins","/Users/Shared/semio-store/v1/origins");STATE=opt("state",os.path.expanduser("~/.local/share/semio/kept-apart.json"));BOARD=opt("board","repo").split(" ")
try:S=json.load(open(STATE))
except(OSError,ValueError):S={}
def say(t):
    line=time.strftime("%d. %T ")+t;open(LOG,"a",encoding="utf8").write(line+"\n");print(line,flush=True)
def area(p):q=p.split("/");return "/".join(q[:3] if len(q)>3 else q[:-1]) or "(top)"
def entry(m,rows):
    n=len(rows);C=collections.Counter(area(r[0]) for r in rows);old=time.strftime("%d.%m.%Y",time.localtime(min(r[3] for r in rows)/1000));top="; ".join(f"{k} ({v})" for k,v in C.most_common(8));more=len(C)-8;tail=f"; and {more} more folders" if more>0 else "";tailde=f"; und {more} weitere Ordner" if more>0 else ""
    en=f"{m}: {n} own files are on this machine only. The sync does not send them until their author changes them again; the oldest is of {old}."
    de=f"{m}: {n} eigene Dateien liegen nur auf diesem Rechner. Der Abgleich sendet sie erst, wenn ihre Autorin oder ihr Autor sie wieder ändert; die älteste ist vom {old}."
    d=f"EN: {en} Nothing was replaced or removed. Folders: {top}{tail}. To look: the list stands in first-start.json in the folder of {m} in the fleet store; each row names path, sum, size and time. To send a file, open it on {m} and save it with a change. What is not needed any more may stay.\n\nDE: {de} Nichts wurde ersetzt oder entfernt. Ordner: {top}{tailde}. Ansehen: Die Liste steht in first-start.json im Ordner von {m} im Flottenspeicher; jede Zeile nennt Pfad, Summe, Größe und Zeit. Zum Senden die Datei auf {m} öffnen und mit einer Änderung speichern. Was nicht mehr gebraucht wird, darf liegen bleiben."
    try:p=subprocess.run(BOARD+["blocker","report","--summary="+en,"--detail="+d,"--severity=degrading","--category=replica","--suggestion=The authors look through the list and send or give up each file","--suggestion-kind=process","--scope=local","--language=en"],cwd="/Users/ueli/Documents/semio",capture_output=True,timeout=120)
    except(OSError,subprocess.TimeoutExpired)as e:return None,type(e).__name__
    o=(p.stdout+p.stderr).decode(errors="replace").strip();return (o.split("\n")[0][:200] if p.returncode==0 else None),o[-200:]
while True:
    for f in sorted(glob.glob(O+"/*/first-start.json")):
        m=f.split("/")[-2]
        try:x=json.load(open(f,encoding="utf8"));b=x["body"];k=hashlib.sha256(b.encode()).hexdigest();rows=json.loads(b)["rows"] if x.get("version")==1 and k==x["sha256"] else None
        except(OSError,ValueError,KeyError,TypeError):k=rows=None
        if rows is None:
            if S.get(m)!="unfit":S[m]="unfit";say(f"NOT USED: first-start.json of {m} does not fit its own sum or form")
            continue
        if S.get(m)==k:continue
        if not rows:S[m]=k;say(f"{m}: nothing kept apart");continue
        e,why=entry(m,rows)
        if e:S[m]=k;say(f"ENTRY {m} {len(rows)} files: {e}")
        else:say(f"BOARD DID NOT TAKE {m}: {why}")
    json.dump(S,open(STATE+".new","w"));os.replace(STATE+".new",STATE)
    if "--once" in sys.argv or time.time()>=end:break
    time.sleep(120)
