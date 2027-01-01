"""🧮️ For what one Mac set aside in the last <hours>: secures each text up to 1 MiB (verb `lost`, op `read`), and counts its lines that stand neither in that Mac's file of now nor in the version the Mac shared with the fleet before. Changes nothing on the Mac. Usage: set-aside-lines-now.py <g1-m17> <hours>"""
import base64,hashlib,json,os,subprocess,sys,time
R="/Users/ueli/Documents/semio";os.environ["SEMIO_LANGUAGE"]="en";m,h=sys.argv[1],float(sys.argv[2]);D=os.path.expanduser("~/.local/share/semio/set-aside-secured/")+m+"/";os.makedirs(D,exist_ok=True,mode=0o700)
def call(v,i):
    q=subprocess.run(["repo","fleet","mesh","call",m,v,"--json","--input="+json.dumps(i,ensure_ascii=False)],cwd=R,capture_output=True,timeout=120).stdout.decode();return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]
X=call("lost",{"op":"list","sinceMs":int((time.time()-h*3600)*1000),"limit":1000})["rows"];small=[x for x in X if x["bytes"]<=1<<20];text={};now={}
for i in range(0,len(small),20):
    for y in call("lost",{"op":"read","rounds":[x["round"] for x in small[i:i+20]]})["rows"]:
        if "base64" in y:text[y["round"]]=base64.b64decode(y["base64"])
P=sorted({x["path"] for x in small})
for i in range(0,len(P),20):
    for y in call("read",{"paths":P[i:i+20]})["rows"]:
        if "base64" in y:now[y["path"]]=base64.b64decode(y["base64"])
flat=lambda b:{"".join(l.split()) for l in b.decode("utf8","replace").split("\n")}-{""}
for x in X:
    t=time.strftime("%T",time.localtime(x["writtenMs"]/1000));b=text.get(x["round"])
    if b is None:print(t,"TOO LARGE OR REFUSED",x["bytes"],"by",x["origin"],x["path"]);continue
    k=hashlib.sha256(b).hexdigest()
    if k==x["sha256"] and not os.path.exists(D+k):open(D+k,"wb").write(b);open(D+k+".path","w",encoding="utf8").write(x["path"]+"\n"+x["round"]+"\n")
    if x["path"] not in now:print(t,"NO FILE THERE NOW","by",x["origin"],x["path"]);continue
    miss=flat(b)-flat(now[x["path"]]);print(t,k[:12],f"lines not in the file of now: {len(miss)} of {len(flat(b))}","by",x["origin"],x["path"][-88:]);[print("        ",l[:150]) for l in sorted(miss,key=len,reverse=True)[:3]]
