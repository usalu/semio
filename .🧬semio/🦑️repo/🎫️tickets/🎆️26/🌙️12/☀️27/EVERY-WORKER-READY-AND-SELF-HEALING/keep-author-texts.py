"""🧷️ Keeps every version of a few named files of one Mac while their author works on them: reads them by the mesh (verb `read`; nothing changes there), checks the sum, and writes each new text as `own-texts-secured/<mac>/<sum>` with path and time beside it. Says every new version, and RING when a text goes back to one that was kept earlier. Usage: keep-author-texts.py <mac> <hours> <minutes between> <path>…"""
import base64,hashlib,json,os,subprocess,sys,time
R="/Users/ueli/Documents/semio";m,hours,gap,P=sys.argv[1],float(sys.argv[2]),float(sys.argv[3])*60,sys.argv[4:];D=os.path.expanduser("~/.local/share/semio/own-texts-secured/")+m+"/";os.makedirs(D,exist_ok=True,mode=0o700);os.environ["SEMIO_LANGUAGE"]="en";seen={p:[] for p in P};end=time.time()+hours*3600
def read():
    try:
        q=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--input="+json.dumps({"paths":P},ensure_ascii=False)],cwd=R,capture_output=True,timeout=120).stdout.decode();d=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0];return {y["path"]:y for y in d["result"]["rows"]}
    except(ValueError,KeyError,OSError,subprocess.TimeoutExpired)as e:print(time.strftime("%T"),"no answer:",type(e).__name__,flush=True);return {}
while True:
    got=read()
    for p in P:
        y=got.get(p)
        if y is None:continue
        if "base64" not in y:
            k="refused: "+str(y.get("error") or sorted(y))[:120]
        else:
            b=base64.b64decode(y["base64"]);k=hashlib.sha256(b).hexdigest()
            if not os.path.exists(D+k):
                open(D+k+".new","wb").write(b);os.replace(D+k+".new",D+k);open(D+k+".path","w",encoding="utf8").write(p+"\n"+time.strftime("%d.%m.%Y %T")+"\n")
            if hashlib.sha256(open(D+k,"rb").read()).hexdigest()!=k:print("SUM WRONG",p,flush=True);continue
        if seen[p] and seen[p][-1]==k:continue
        print(time.strftime("%T"),"RING went back" if k in seen[p] else "kept",k[:12],len(y.get("base64",""))*3//4,p[-60:],flush=True);seen[p].append(k)
    if time.time()+gap>=end:break
    time.sleep(gap)
print("END",flush=True)
