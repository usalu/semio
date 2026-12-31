"""🧺️ Asks one machine which texts its sync set aside for the named paths only (read-only verb `lost`: the list, then the texts of the rows that match) and secures them below ~/.local/share/semio/<m>-set-aside-paths/. Usage: python3 -I lost-of-paths.py <m01> <days back> <file with one path per line>"""
import base64,fcntl,hashlib,json,os,subprocess,sys,time
m,days,P=sys.argv[1],float(sys.argv[2]),set(open(sys.argv[3],encoding="utf8").read().split("\n"))-{""};H=os.path.expanduser("~/.local/share/semio/");O=H+m+"-set-aside-paths/";os.makedirs(O,exist_ok=True,mode=0o700)
def ask(q):
    with open(H+"mesh-one-"+m+".lock","w") as h:
        fcntl.flock(h,fcntl.LOCK_EX);r=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"lost","--json","--input="+json.dumps(q)],capture_output=True,text=True,timeout=100,env={**os.environ,"SEMIO_LANGUAGE":"en"})
    d=json.loads(r.stdout[r.stdout.index("{"):])
    if not d.get("ok"):raise SystemExit(str(d)[:300])
    return d["result"]
rows=[];n=0;after=None;end=time.time()+900
while time.time()<end:
    r=ask({"op":"list","sinceMs":int((time.time()-days*86400)*1000),"limit":400,**({"after":after} if after else {})});n+=len(r["rows"]);rows+=[x for x in r["rows"] if x["path"] in P];after=r.get("next");print(time.strftime("%T"),n,len(rows),time.strftime("%d %H:%M",time.localtime(r["rows"][-1]["eventMs"]/1000)) if r["rows"] else "",flush=True)
    if not after:break
print(time.strftime("%T"),m,"rows looked at",n,"to the end" if not after else "NOT to the end","| of the paths",len(rows))
for i in range(0,len(rows),8):
    r=ask({"op":"read","rounds":[x["round"] for x in rows[i:i+8]]})
    for v in r.values():
        for x in v if isinstance(v,list) else []:
            if isinstance(x,dict) and "base64" in x:b=base64.b64decode(x["base64"]);open(O+hashlib.sha256(b).hexdigest(),"wb").write(b)
json.dump(rows,open(O+"index.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
for x in sorted(rows,key=lambda x:x["eventMs"]):print(time.strftime("%d %H:%M",time.localtime(x["eventMs"]/1000)),x["origin"],x["sha256"][:8],"here" if os.path.isfile(O+x["sha256"]) else "NO TEXT",x["path"][-80:])
