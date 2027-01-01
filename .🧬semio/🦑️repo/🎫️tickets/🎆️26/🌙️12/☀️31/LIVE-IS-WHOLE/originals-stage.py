"""📥️ Lays at most eight double files as one stage, each as its original author's Mac has it, from the secured texts, and names every other running Mac's text that would be replaced (replacesOwnNewTexts: path, Mac, whole sum). Takes only files originals-list.py found free of objections in its last run, which must be younger than ten minutes, and refuses a path live has. Lands nothing; whose yes and which entry are filled in afterwards. Usage, from the checkout root: python3 -I originals-stage.py <name> <title> <end of a path…>"""
import hashlib,json,os,shutil,sys,time
D=os.path.dirname(os.path.abspath(__file__))+"/";S=os.path.expanduser("~/.local/share/semio/");H=S+"own-texts-secured/";J=D+"🗑️generated/originals.json";name,title,ends=sys.argv[1],sys.argv[2],sys.argv[3:]
if time.time()-os.path.getmtime(J)>600:sys.exit("originals-list.py ran more than ten minutes ago")
if len(ends)>8:sys.exit("more than eight files")
O=json.load(open(J,encoding="utf8"));T=S+name+"-stage/";take=[]
for e in ends:
    f=[x for x in O if x["path"].endswith(e)]
    if len(f)!=1:sys.exit(f"{len(f)} files end with {e}")
    if f[0]["against"] or os.path.exists(f[0]["path"]):sys.exit(f"not free: {e} {f[0]['against']}")
    take.append(f[0])
if os.path.exists(T):sys.exit("the stage exists")
rows=[]
for x in take:
    p,o=x["path"],x["original"];s=x["on"][o][0];b=open(H+"g1-"+o+"/"+s,"rb").read()
    if hashlib.sha256(b).hexdigest()!=s:sys.exit("secured text differs from its sum: "+p)
    os.makedirs(os.path.dirname(T+"tree/"+p),exist_ok=True);open(T+"tree/"+p,"wb").write(b);rows+=[{"machine":"g1-"+m,"path":p,"sha256":v[0],"told":""} for m,v in x["on"].items() if v[0]!=s];print("g1-"+o,s[:12],"over",{m:v[0][:8] for m,v in x["on"].items() if m!=o},p[-70:])
json.dump({"version":1,"id":name,"lane":"agent","title":title,"after":[],"deletes":[],"bases":{x["path"]:None for x in take},"replacesOwnNewTexts":{"whose":"","atMs":0,"reason":"the journals show the author, whose version is the oldest; rule of 1 January 2027, 11:08","texts":rows}},open(T+"stage.json","w",encoding="utf8"),ensure_ascii=False)
