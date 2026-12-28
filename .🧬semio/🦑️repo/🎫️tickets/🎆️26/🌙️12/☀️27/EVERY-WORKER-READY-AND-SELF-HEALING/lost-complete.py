"""Completes the copy of what a worker has set aside (`lost`, read-only) in an existing folder with `rows.json` and `files/<round>/<path>`: lists again, page by page, asks a page with a damaged name again, fetches what is not there yet, checks every saved file by checksum and writes `check.json`. Arguments: worker, folder."""
import base64,hashlib,json,os,re,subprocess,sys,time
W,D=sys.argv[1],os.path.expanduser(sys.argv[2]).rstrip("/")+"/";os.chdir("/Users/ueli/Documents/semio");os.environ["SEMIO_REPO_SELF_REINSTALL"]="off";say=lambda *a:print(time.strftime("%T"),*a,flush=True)
secret=re.compile(r"(^|/)(\.env(\..*)?|\.npmrc|\.netrc|id_(rsa|ed25519)[^/]*|[^/]*\.(pem|key|p12|pfx))$")
def call(q):
    for n in range(8):
        try:
            t=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",W,"lost","--json","--language=en","--input=-"],input=json.dumps(q,ensure_ascii=False).encode(),capture_output=True,timeout=240).stdout.decode(errors="replace");return json.JSONDecoder().raw_decode(t[t.index('{"ok"'):])[0]["result"]
        except Exception as e: say("try",n+1,type(e).__name__);time.sleep(15*(n+1))
    raise SystemExit("no answer")
def page(q):
    a=call(q)
    for _ in range(4):
        if "\ufffd" not in json.dumps(a,ensure_ascii=False): break
        b=call(q);same=json.dumps(a["rows"])==json.dumps(b["rows"]);a=b
        if same: break
    return a
rows=[];after=None
while True:
    a=page({"op":"list","sinceMs":0,"limit":1000,**({"after":after} if after else {})});rows+=a["rows"];say("listed",len(rows));after=a.get("next") or a.get("rest")
    if not after or not a["rows"]: break
old={r["round"]:r for r in json.load(open(D+"rows.json",encoding="utf-8"))};new=[r for r in rows if r["round"] not in old];gone=[k for k in old if k not in {r["round"] for r in rows}];say("rows now",len(rows),"before",len(old),"new",len(new),"no longer there",len(gone),"damaged names",sum("\ufffd" in r["path"] for r in rows))
where=lambda r:D+"files/"+r["round"]+"/"+r["path"];have=lambda r:os.path.exists(where(r)) and hashlib.sha256(open(where(r),"rb").read()).hexdigest()==r["sha256"]
named=[r for r in rows if secret.search(r["path"])];todo=[r for r in rows if r not in named and not have(r)];by={r["round"]:r for r in todo};q=list(by);refused=[];say("to fetch",len(q),"named only",len(named))
while q:
    a=call({"op":"read","rounds":q[:24]});got=set()
    for x in a["rows"]:
        k=x.get("round");got.add(k);r=by.get(k)
        if r is None: continue
        if x.get("base64") is None: refused.append([r["path"],r["bytes"],str(x.get("error"))]);continue
        b=base64.b64decode(x["base64"])
        if hashlib.sha256(b).hexdigest()!=r["sha256"]: refused.append([r["path"],r["bytes"],"checksum differs"]);continue
        os.makedirs(os.path.dirname(where(r)),exist_ok=True);open(where(r),"wb").write(b)
    if not got: refused+=[[by[k]["path"],by[k]["bytes"],"no progress"] for k in q];break
    q=[k for k in q if k not in got]
all_=list({**old,**{r["round"]:r for r in rows}}.values());json.dump(all_,open(D+"rows.json","w",encoding="utf-8"),ensure_ascii=False)
miss=[[r["path"],r["bytes"]] for r in rows if r not in named and not have(r)];json.dump({"worker":W,"atMs":int(time.time()*1000),"rows":len(rows),"saved":sum(map(have,rows)),"missing":miss,"refused":refused,"namedOnly":[[r["path"],r["bytes"]] for r in named],"complete":not miss and not named},open(D+"check.json","w",encoding="utf-8"),ensure_ascii=False,indent=1);say("saved",sum(map(have,rows)),"of",len(rows),"missing",len(miss),[m[0][-60:]+f" {m[1]}" for m in miss[:15]])
