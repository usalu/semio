"""🧲️ Says for each Mac whether the cured clearing may be called there now: the six files of a-clearing-detaches-its-own-image-stage lie there as on live, the lease of 1 January, 14:46, included (verb `read`), its tool was taken over after the last of them was written there, and nobody builds or waits (grants and waiting requests, records at most two minutes old; services that only wait for input and grants older than a day do not count, the latter are named). Calls nothing. With --until-ready=<minutes> it looks every minute and ends at the first Mac that is ready. Usage: ready-for-the-clearing.py [--until-ready=600] <g1-m18> <g1-m10>"""
import hashlib,json,os,subprocess,sys,time
R="/Users/ueli/Documents/semio";O="/Users/Shared/semio-store/v1/origins/";T=os.path.expanduser("~/.local/share/semio/a-clearing-detaches-its-own-image-stage/tree/");os.environ["SEMIO_LANGUAGE"]="en"
M=[a for a in sys.argv[1:] if not a.startswith("--")];wait=next((float(a.split("=")[1]) for a in sys.argv if a.startswith("--until-ready=")),0);P={p[len(T):]:hashlib.sha256(open(R+"/"+p[len(T):],"rb").read()).hexdigest() for d,_,F in os.walk(T) for f in F if not f.startswith("._") for p in [d+"/"+f]};have={};old={}
def files(m):
    if have.get(m):return have[m],[]
    q=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--input="+json.dumps({"paths":sorted(P)},ensure_ascii=False)],cwd=R,capture_output=True,timeout=120).stdout.decode();rows={y["path"]:y for y in json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]["rows"]};lack=[p for p in P if rows.get(p,{}).get("sha256")!=P[p]]
    if not lack:have[m]=max(rows[p]["mtimeMs"] for p in P)
    return have.get(m),lack
def why(m):
    now=time.time()*1000;o=lambda f:json.load(open(O+m+"/"+f));g,w,h,p=o("grants.json"),o("waiters.json"),o("host.json"),o("promoted.json");busy=[x["operation"]+" "+str(x["ageSeconds"])+" s" for x in g["top"] if x["operation"]!="interactive-service" and x["ageSeconds"]<86400];old[m]=[str(x["ageSeconds"]//3600)+" h" for x in g["top"] if x["operation"]!="interactive-service" and x["ageSeconds"]>=86400];N=[]
    if now-min(g["atMs"],w["atMs"],h["atMs"])>120000:N.append("records too old")
    if busy or g["count"]>len(g["top"]):N.append("builds: "+", ".join(busy or ["more grants than listed"]))
    if w["count"]:N.append(f"{w['count']} waiting")
    f=h["disk"]["freeBytes"]/2**30
    if f<4:N.append("below 4 GiB")
    if not N or not wait:
        at,lack=files(m)
        if lack:N.append(f"lacks {len(lack)} of {len(P)} files")
        elif p["promotedAtMs"]<at:N.append("tool not taken over since "+time.strftime("%T",time.localtime(at/1000)))
    return N,f
end=time.time()+wait*60;told={}
while True:
    for m in M:
        try:N,f=why(m)
        except(OSError,ValueError,KeyError,subprocess.TimeoutExpired)as e:N,f=["no answer: "+type(e).__name__],0
        if not wait or not N or told.get(m)!=[x.split(" ")[0] for x in N] and not wait:print(time.strftime("%T"),m,"READY" if not N else "not yet: "+"; ".join(N),f"free {f:.1f} GiB"+(", left out as no build: a grant "+", ".join(old[m])+" old" if old.get(m) else ""),flush=True)
        if wait and not N:sys.exit()
    if time.time()>=end:break
    time.sleep(60)
if wait:print("time is up")
