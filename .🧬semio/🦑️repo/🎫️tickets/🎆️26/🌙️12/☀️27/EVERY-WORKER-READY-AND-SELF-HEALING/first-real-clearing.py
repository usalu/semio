"""🧹️ The first real run of the cured clearing on one Mac, by the word of the coordinating session (1 January 2027, about 10:47): a dry run whose whole answer is kept; and ends there when that shows 3 GiB or less; before it, it waits until the files lie there and the Mac has taken over the tools since; then it waits for a minute in which the Mac has the cure and its tool, grants nothing but services that wait for input, and twice, ten seconds apart, shows no build; then one real run of `repository-partitions`, nothing else. Writes free disk before, right after and after five minutes, and follows for ten minutes the requests that were waiting. Gives up at <HH:MM>. Waiting requests do not stop it, as decided. Usage: first-real-clearing.py <g1-m16> <HH:MM> <log>"""
import glob,json,os,subprocess,sys,time
m,until,LOG=sys.argv[1],time.mktime(time.strptime(time.strftime("%d.%m.%Y ")+sys.argv[2],"%d.%m.%Y %H:%M")),sys.argv[3];O="/Users/Shared/semio-store/v1/origins/"+m+"/";G=2**30;LEAST=3;H=os.path.dirname(os.path.abspath(__file__))
def say(*a):
    t=time.strftime("%T ")+" ".join(map(str,a));open(LOG,"a",encoding="utf8").write(t+"\n");print(t,flush=True)
rd=lambda f:json.load(open(O+f));free=lambda:rd("host.json")["disk"]["freeBytes"]/G
def builds():
    g=rd("grants.json");old=time.time()-g["atMs"]/1000
    if old>60:return ["record "+str(int(old))+" s old"]
    return [x["operation"]+" "+str(x["ageSeconds"])+" s" for x in g["top"] if x["operation"]!="interactive-service"]+(["more grants than listed"] if g["count"]>len(g["top"]) else [])
def ask(real):
    t=time.time();p=subprocess.run(["repo","--language=en","fleet","collect",m,"--what=repository-partitions","--wait=420"]+([] if real else ["--dry-run"]),capture_output=True,text=True,timeout=600,cwd="/Users/ueli/Documents/semio")
    for f in sorted(glob.glob(O+"collect-result-*.json"),key=os.path.getmtime,reverse=True):
        d=json.load(open(f));d=d.get("result",d)
        if d.get("requester")=="g1-server" and d.get("startedAtMs",0)/1000>t-15 and bool(d.get("dryRun"))==(not real):
            json.dump(d,open(f"{H}/clearing-{m}-{'real' if real else 'dry'}-{time.strftime('%H%M%S')}.json","w"),ensure_ascii=False,indent=1);return d
    say("no answer:",(p.stdout+p.stderr).strip()[-300:]);return None
def tell(d):
    for c in d["classes"]:say(c["class"],c["state"],f"{c.get('bytes',0)/G:.1f} GiB","takes",[(i["path"],round(i["bytes"]/G,1)) for i in c.get("items",[])],"keeps",[(k["reason"],k["count"],round(k["bytes"]/G,1)) for k in c.get("kept",[])])
r=subprocess.run([sys.executable,H+"/ready-for-the-clearing.py",m],capture_output=True,text=True).stdout;say("check:",r.strip()[:200])
while "lacks" in r or "not taken over" in r or not r.strip():
    if time.time()>=until:say("STOP: the files or the tools did not arrive until",sys.argv[2]);sys.exit(2)
    time.sleep(40);r=subprocess.run([sys.executable,"-B",H+"/ready-for-the-clearing.py",m],capture_output=True,text=True).stdout
say("files there and tools taken over:",r.strip()[:200])
d=ask(False)
if not d:sys.exit(3)
say("DRY RUN");tell(d);shown=sum(c.get("bytes",0) for c in d["classes"])/G
if shown<=LEAST:say(f"NOT CLEARED: the dry run shows only {shown:.1f} GiB, the least is {LEAST}");sys.exit(0)
while time.time()<until:
    a=builds()
    if not a:
        time.sleep(10)
        if not builds():break
    time.sleep(4)
else:say("NO SUCH MINUTE until",sys.argv[2]);sys.exit(4)
w=rd("waiters.json")["longest"];before=free();say("no build twice, ten seconds apart; free before",round(before,2),"waiting",[(x["operation"],x["waitingSeconds"]) for x in w]);d=ask(True);after=free();say("REAL RUN","free right after",round(after,2));
if d:tell(d)
t=time.time();told=False;seen=set()
while time.time()-t<600:
    time.sleep(15);a=builds();x=rd("waiters.json");k=(tuple(y.split(" ")[0] for y in a),x["count"])
    if k not in seen:seen.add(k);say("builds",a or "none","| waiting",x["count"])
    if time.time()-t>300 and not told:told=True;say("free after five minutes",round(free(),2))
say(f"LINE {m}: shown {shown:.1f} GiB, freed {after-before:.1f} right after, {free()-before:.1f} after ten minutes, builds seen afterwards: "+(", ".join(sorted({y for x in seen for y in x[0]})) or "none"));say("END free",round(free(),2),"gained",round(free()-before,2),"waiting",[(y["operation"],y["waitingSeconds"]) for y in rd("waiters.json")["longest"]])
