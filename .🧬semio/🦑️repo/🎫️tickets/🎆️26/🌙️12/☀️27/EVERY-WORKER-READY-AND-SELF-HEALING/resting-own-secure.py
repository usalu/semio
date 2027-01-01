"""🧷️ Secures the own texts of resting Macs that a landing went past, from `resting-own-texts.jsonl` of fast-landings: reads each now (verb `read`), asks again for what an answer left over, keeps it by sum in `own-texts-secured/<mac>/`. Every path ends in exactly one count. Changes nothing on the Mac. Usage: resting-own-secure.py <g1-m08>…"""
import base64,collections,hashlib,json,os,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";os.environ["SEMIO_LANGUAGE"]="en";D=os.path.expanduser("~/.local/share/semio/own-texts-secured/");by=collections.defaultdict(set)
for l in open(H+"/../FAST-LANDINGS-AND-TESTS/resting-own-texts.jsonl",encoding="utf8"):
    r=json.loads(l);m=r.get("mac") or r.get("machine");by[m if m.startswith("g1-") else "g1-"+m].add(r["path"])
for m in sys.argv[1:]:
    P=sorted(by[m]);c=collections.Counter();names=[];tries=0
    while P and tries<60:
        tries+=1;g=P[:12]
        try:q=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--input="+json.dumps({"paths":g},ensure_ascii=False)],cwd=R,capture_output=True,timeout=120).stdout.decode();rows=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]["rows"]
        except(ValueError,KeyError,subprocess.TimeoutExpired):time.sleep(5);continue
        got={y["path"] for y in rows}&set(g)
        if not got:c["never answered"]+=1;names.append(g[0]);P.remove(g[0]);continue
        P=[p for p in P if p not in got]
        for y in rows:
            if y["path"] not in got:continue
            if "base64" not in y:k=str(y.get("error"));c[k]+=1;names+=[] if k=="missing" else [y["path"]+" ("+k+")"];continue
            b=base64.b64decode(y["base64"]);k=hashlib.sha256(b).hexdigest();t=D+m+"/"+k
            if os.path.isfile(R+y["path"]) and open(R+y["path"],"rb").read()==b:c["same as live"]+=1
            elif os.path.exists(t):c["secured before"]+=1
            else:
                os.makedirs(D+m,exist_ok=True,mode=0o700);open(t,"wb").write(b);open(t+".path","w",encoding="utf8").write(y["path"]+"\n");c["secured now"]+=1
    print(time.strftime("%T"),m,"paths",len(by[m]),"| counted",sum(c.values()),dict(c),"| left",len(P),[n[-90:] for n in names[:6]],flush=True)
