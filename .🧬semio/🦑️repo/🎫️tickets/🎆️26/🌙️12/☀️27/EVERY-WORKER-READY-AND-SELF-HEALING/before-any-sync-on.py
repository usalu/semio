"""🚪️ Everything that has to be true before the sync of a resting Mac is switched on, in one look. It switches nothing. Asks the Mac itself: is the sync off, is a reset open. Counts from the lists here: own files an open reset would take away, whether all of them are secured. Calls `before-a-sync-on.py` of fast-landings: own texts a landing went past. Names the joins and words that only people can tick (`before-any-sync-on.json`); one is ticked with `--done=<number>:<who, where>` and stays ticked. EXIT 0 only when nothing is open; 1: open points; 2: the Mac does not answer, nothing is known. Usage: before-any-sync-on.py <g1-m06> [--done=2:"who, where"]"""
import json,os,re,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio";os.environ["SEMIO_LANGUAGE"]="en";m=next(a for a in sys.argv[1:] if re.fullmatch(r"g1-m\d\d",a));DONE=H+"before-any-sync-on-done.json"
try:done=json.load(open(DONE))
except(OSError,ValueError):done={}
J=json.load(open(H+"before-any-sync-on.json"));points=J.get(m,[])+J["all"]
for a in sys.argv[1:]:
    if a.startswith("--done="):
        n,who=a[7:].split(":",1);done.setdefault(m,{})[points[int(n)-1]]=who+", "+time.strftime("%d.%m.%Y %H:%M");json.dump(done,open(DONE,"w",encoding="utf8"),ensure_ascii=False,indent=1)
bad=[];out=lambda ok,t:(print(("  ok    " if ok else "  OPEN  ")+t),ok or bad.append(t))
try:
    q=subprocess.run(["repo","fleet","mesh","call",m,"status","--json"],cwd=R,capture_output=True,timeout=100).stdout.decode();f=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]["boot"]["facts"]
except(ValueError,KeyError,OSError,subprocess.TimeoutExpired):print(m,"DOES NOT ANSWER, nothing is known");sys.exit(2)
print(m,time.strftime("%d.%m.%Y %T"),"sync","off" if (f.get("sync") or {}).get("enabled") is False else "ON ALREADY");reset=bool(f["resync"]["rebaseline"]);out(not reset,"a reset is open there: switched on, it takes own files away" if reset else "no reset is open")
p=H+"in-danger/"+m+".tsv"
if os.path.exists(p):
    X=[l.split("\t") for l in open(p,encoding="utf8")][1:];n=sum(x[5]!="yes" for x in X);out(n==0,f"{len(X)} own files older than its reset are listed (lower bound), {n} of them not secured")
w=H+"own-files-"+m+"-compare-2027-01-01.log";out(os.path.exists(w) and " END " in open(w).read(),"the full list of its own files is made and secured")
r=subprocess.run([sys.executable,"-I",H+"../FAST-LANDINGS-AND-TESTS/before-a-sync-on.py",m],capture_output=True,text=True,timeout=300);out(r.returncode==0,"no own text there that a landing went past" if r.returncode==0 else "the Mac does not answer fast-landings' question" if r.returncode==2 else "own texts that a landing went past:\n          "+"\n          ".join((r.stdout+r.stderr).strip().split("\n")[:12]))
for i,t in enumerate(points,1):
    d=done.get(m,{}).get(t);out(bool(d),f"{i}. {t}"+(f" ({d})" if d else ""))
print(f"{len(bad)} open: DO NOT SWITCH ON" if bad else "nothing open");sys.exit(1 if bad else 0)
