"""🛑️ Guards the unsent work of g1-m08 by the standing word of the coordinating session (1 January 2027, until 12:00): it gives that Mac alone `sync-off`, once, when (a) the sync has set aside a text of its own that no journal knows and the file there is now whole a sent version (or gone), or (b) the head of its journal moves or its journal gets a new entry. A joined text is no case. Nothing else is ever asked of the Mac: no restart, no clearing, no `sync-on`. The head is looked at every 2 seconds, what was set aside every 30. Usage: own-work-guard.py <until HH:MM> | --try"""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
M="g1-m08";R="/Users/ueli/Documents/semio";O="/Users/Shared/semio-store/v1/origins/";os.environ["SEMIO_LANGUAGE"]="en"
say=lambda *a:print(time.strftime("%d. %T"),*a,flush=True)
def call(verb,inp=None):
    q=subprocess.run(["repo","fleet","mesh","call",M,verb,"--json"]+([] if inp is None else ["--input="+json.dumps(inp,ensure_ascii=False)]),cwd=R,capture_output=True,timeout=100).stdout.decode();r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
    if not r["ok"]:raise OSError(json.dumps(r)[:200])
    return r["result"]
def judge(now,known,sent):
    """⚖️ The exact rule (coordinating session, 1 January 2027): only a text set aside WHOLE counts. `known`: a journal has the set-aside text, so it is not own work. Otherwise `replaced` when the file there today is gone or unread, or is byte for byte a version that was sent (`sent`); a file that is no sent version was joined, whatever its lines look like."""
    if known:return "known"
    return "replaced" if now is None or sent else "joined"
def journals(shas):
    found=set()
    for f in glob.glob(O+"*/segments/*.jsonl"):
        if "/._" in f:continue
        for l in open(f,errors="replace"):
            i=l.find('"sha256":"')
            if i>0 and l[i+10:i+74] in shas:found.add(l[i+10:i+74])
    return found
def mark():
    D=O+M+"/segments/";return open(O+M+"/head.json").read(),tuple(sorted((n,os.path.getsize(D+n)) for n in os.listdir(D) if n.endswith(".jsonl") and not n.startswith("._")))
if "--try" in sys.argv:
    assert judge(b"x",True,True)=="known" and judge(None,False,False)=="replaced" and judge(b"x",False,True)=="replaced" and judge(b"x",False,False)=="joined"
    h,s=mark();assert json.loads(h)["hlc"].endswith(M) and s;r=call("lost",{"op":"list","sinceMs":(time.time()-6*3600)*1000,"limit":200})["rows"];x=r[-1]
    got=call("lost",{"op":"read","rounds":[x["round"]]})["rows"][0];print("fields",sorted(got),"sum right",hashlib.sha256(base64.b64decode(got["base64"])).hexdigest()==x["sha256"],"known",x["sha256"] in journals({x["sha256"]}));print("tried, nothing switched");sys.exit()
end=time.mktime(time.strptime(time.strftime("%Y%m%d ")+sys.argv[1],"%Y%m%d %H:%M"));t0=time.time()*1000;first=mark();seen=set();last=0
def off(why):
    say("RING",why)
    for n in range(5):
        try:say("sync-off",json.dumps(call("sync-off"))[:200]);return
        except Exception as e:say("SYNC-OFF FAILED, try",n+1,repr(e)[:200]);time.sleep(5)
say("guarding",M,"until",sys.argv[1],"head",first[0][:140]);bad=0
while time.time()<end:
    try:
        m=mark()
        if m!=first:
            time.sleep(1)
            if mark()!=first:off("its journal moved: "+m[0][:140]);sys.exit()
    except OSError:pass
    if time.time()-last>30:
        last=time.time()
        try:
            new=[x for x in call("lost",{"op":"list","sinceMs":t0-7200000,"limit":200})["rows"] if (x.get("writtenMs") or 0)>=t0 and x["round"] not in seen];bad=0
            if new:
                known=journals({x["sha256"] for x in new})
                for x in new:
                    own=None;now=None
                    if x["sha256"] not in known:
                        for r in call("lost",{"op":"read","rounds":[x["round"]]})["rows"]:own=base64.b64decode(r["base64"]) if "base64" in r else None
                        for r in call("read",{"paths":[x["path"]]})["rows"]:now=base64.b64decode(r["base64"]) if "base64" in r else None
                    d=None if now is None else hashlib.sha256(now).hexdigest();v=judge(now,x["sha256"] in known,d is not None and d in journals({d}));say("set aside",v,x["sha256"][:12],x["path"][-110:])
                    if v=="replaced":
                        off("own text replaced: "+x["path"])
                        if own is not None:
                            D=os.path.expanduser("~/.local/share/semio/own-texts-secured/"+M+"/");h=hashlib.sha256(own).hexdigest();open(D+h,"wb").write(own);open(D+h+".path","w").write(x["path"]);say("secured",h[:12])
                        sys.exit()
                    seen.add(x["round"])
        except Exception as e:
            bad+=1
            if bad in(4,20,100):say("RING cannot look at what was set aside,",bad,"times:",repr(e)[:160])
    time.sleep(2)
say("END, nothing happened")
