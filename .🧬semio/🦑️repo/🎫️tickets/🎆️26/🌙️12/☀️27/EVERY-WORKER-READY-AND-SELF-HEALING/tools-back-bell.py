"""🧰️ Follows a Mac whose half-arrived tools do not load: every minute one line with free disk and waiting files; every three minutes it asks the gate for the sums of the eight texts of 2 January 2027, 05:38, and compares them with live. Ends with RING when all eight are there, when the disk was below the line (2 GiB plus 1 %) for 15 minutes in a row, or when it was above it for 30 minutes and the files waiting for the checkout did not become fewer. Reads only. Usage: tools-back-bell.py <g1-m01> <hours> <log>"""
import hashlib,json,os,subprocess,sys,time
m,hours,log=sys.argv[1],float(sys.argv[2]),sys.argv[3];L="/Users/ueli/Documents/semio/";P="🧰️framework/🛍️products/🦑️repo/🔨️modules/";W=P+"🤝️shared-worktree/";B=W+"🚧️boundary/";D="/Users/Shared/semio-store/v1/origins/"+m+"/"
F=[P+"📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs",P+"📚️library/🏗️build/🪪️graph-state/📍️cursor/🟦️.ts",W+"🔁️replica/🔠️case-guard/🟦️.ts",B+"🔤️fold/📜️script.ts",B+"🔤️fold/🦀️.rs",B+"🟦️.ts",B+"🧪️tests/🟦️.ts",B+"🧪️tests/🦀️.rs"]
def say(*x):
    t=" ".join(map(str,(time.strftime("%T"),*x)));print(t,flush=True);open(log,"a",encoding="utf8").write(t+"\n")
def there():
    try:q=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--input=-"],input=json.dumps({"paths":F},ensure_ascii=False),capture_output=True,text=True,timeout=60,cwd=L,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout;R=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]["rows"]
    except (ValueError,KeyError,subprocess.TimeoutExpired):return None
    return sum(r.get("sha256")==hashlib.sha256(open(L+r["path"],"rb").read()).hexdigest() for r in R if os.path.isfile(L+r["path"]))
end=time.time()+hours*3600;low=None;k=0;n=None;high=None;least=None
while time.time()<end:
    try:h=json.load(open(D+"host.json"));a=json.load(open(D+"attest.json"))
    except (OSError,ValueError):time.sleep(5);continue
    f=h["disk"]["freeBytes"]/2**30;line=2+h["disk"]["totalBytes"]/100/2**30;low=(low or time.time()) if f<line else None
    c=a["queue"]["checkout"]
    if low or least is None or c<least:least=c;high=time.time()
    if k%3==0:n=there()
    say(m,f"{f:.2f} GiB free, line {line:.2f}, {a['expected']-a['files']} wait, {a['queue']['checkout']} for the checkout, {n} of {len(F)} tool texts there");k+=1
    if n==len(F):say("RING all tool texts have arrived on",m);break
    if low and time.time()-low>900:say("RING",m,"has been below its line for 15 minutes");break
    if not low and time.time()-high>1800:say("RING",m,"above its line for 30 minutes and no fewer files wait than",least);break
    time.sleep(60)
