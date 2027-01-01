"""🧱 Lays the stage `stdio-apps-have-a-crate-per-format-stage`: media, video, binary and bim get `appLibraries` in the Stdio composition as image has them, the repo's own generator writes the Rust and the dependency regions in a small copy outside the checkout, and members and lock of the hub follow from the manifests. usage, from the checkout root: python3 -I lay-split-apps-stage.py <bun> <new work folder>"""
import hashlib,json,os,re,shutil,subprocess,sys
BUN,W=sys.argv[1:3];NAME="stdio-apps-have-a-crate-per-format-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME);LIVE=os.getcwd()
H="🌎️hub/🧩️compositions/🗄️stdio/";ART="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts";CONF=H+"🧩️composition/🔣️.json"
def both(name):return[name+"Editor",name+"Viewer"]
SPLIT={"stdio-media":[("🎵️mp3","StdioMp3Apps",both("Mp3")),("🔊️wav","StdioWavApps",both("Wav"))],
"stdio-video":[("🎥️mp4","StdioMp4Apps",both("Mp4")),("📼️avi","StdioAviApps",both("Avi"))],
"stdio-binary":[("💾️binary","StdioBinaryFileApps",both("Binary")),("🗜️deflate","StdioDeflateApps",both("Deflate")),("🎒️zip","StdioZipApps",both("ZipAny")+both("ZipIso21320")),("🌦️epw","StdioEpwApps",both("Epw"))],
"stdio-bim":[("💬️bcf","StdioBcfApps",both("BcfAny")),("🏗️ifc/🏛️2x3-any","StdioIfc2x3AnyApps",both("Ifc2x3Any")),("🏗️ifc/📒️2x3-cobie","StdioIfc2x3CobieApps",both("Ifc2x3Cobie")),("🏗️ifc/📐️2x3-cv20","StdioIfc2x3Cv20Apps",both("Ifc2x3Cv20")),("🏗️ifc/📊️2x3-sav","StdioIfc2x3SavApps",both("Ifc2x3Sav")),("🏗️ifc/🏢️4-any","StdioIfc4AnyApps",both("Ifc4Any")),("🏗️ifc/🌉️4x3-any","StdioIfc4x3AnyApps",both("Ifc4x3Any"))]}
def package(folder):return "semio-hub-stdio-"+"-".join(re.sub(r"^[^a-z0-9]+","",x) for x in folder.split("/"))+("-file" if folder.endswith("binary") else "")
if os.path.exists(W):sys.exit("the work folder exists")
os.makedirs(W+"/"+os.path.dirname(H.rstrip("/")));os.makedirs(W+"/"+os.path.dirname(ART))
for one in(H.rstrip("/"),ART):subprocess.run(["cp","-cR",one,W+"/"+one],check=True)
def read(p,root=W):return open(root+"/"+p,encoding="utf8").read()
def write(p,t):os.makedirs(os.path.dirname(W+"/"+p),exist_ok=True);open(W+"/"+p,"w",encoding="utf8").write(t)
text=read(CONF);made=[]
for owner,parts in SPLIT.items():
    at=text.index('"id": "'+owner+'"');old='"shards": []';k=text.index(old,at);after=text.find('"id": "',at+6)
    if after!=-1 and k>after or '"appLibraries"' in text[at:k]:sys.exit(owner+" is laid out otherwise")
    rows=json.dumps([{"root":"🗃️apps/"+f+"/🦀️.rs","enum":e,"variants":v} for f,e,v in parts],ensure_ascii=False,indent=2).replace("\n","\n      ")
    text=text[:k]+old+',\n      "appLibraries": '+rows+text[k+len(old):]
    for f,e,v in parts:
        base=H+"🗃️apps/"+f;name=package(f);what=" ".join(x.upper() for x in name[len("semio-hub-stdio-"):].split("-"));up="../"*(3+f.count("/"))
        for kind in("","🪪️registration/"):
            t=read(H+"🗃️apps/🪟️bmp/"+kind+"📦️packages/🦀️rust/Cargo.toml").replace("semio-hub-stdio-bmp",name).replace("Stdio BMP","Stdio "+what)
            if f.count("/"):t=t.replace('workspace = "','workspace = "../')
            write(base+"/"+kind+"📦️packages/🦀️rust/Cargo.toml",t);made.append(base+"/"+kind+"📦️packages/🦀️rust")
write(CONF,text)
run="import {prepareStdioComposition} from "+json.dumps(LIVE+"/"+H+"🧩️composition/🟦️.ts")+";for(const owner of "+json.dumps(list(SPLIT))+")console.log(owner,JSON.stringify(prepareStdioComposition("+json.dumps(W)+","+json.dumps(W+"/"+H.rstrip("/"))+",owner)));"
open(W+"/run.ts","w").write(run);subprocess.run([BUN,W+"/run.ts"],check=True,cwd=LIVE)
hub=read("🌎️hub/Cargo.toml",LIVE);a=hub.index("members = [")+11;b=hub.index("\n]",a);members=re.findall(r'"([^"]+)"',hub[a:b]);prefix="🌎️hub/"
if members!=sorted(members):print("members are not sorted on live; the new ones go behind their neighbours")
for m in(x[len(prefix):] for x in made):
    i=next((i for i,x in enumerate(members) if x.startswith("🧩️compositions/🗄️stdio/🗃️apps/") and x>m),None)
    if i is None:i=max(i for i,x in enumerate(members) if x.startswith("🧩️compositions/🗄️stdio/🗃️apps/"))+1
    members.insert(i,m)
write("🌎️hub/Cargo.toml",hub[:a]+"".join('\n    "'+m+'",' for m in members)+hub[b:])
def deps(p):
    t=read(p);return sorted(set(re.findall(r"^([A-Za-z0-9_-]+) = ",t[t.index("[dependencies]"):].split("\n[[")[0].split("\n[package")[0],re.M)))
lock=read("🌎️hub/Cargo.lock",LIVE);head,*blocks=lock.split("[[package]]\n")
def block(name,d):return 'name = "'+name+'"\nversion = "0.1.0"\ndependencies = [\n'+"".join(' "'+x+'",\n' for x in d)+"]\n\n"
names=[re.match(r'name = "([^"]+)"',x)[1] for x in blocks];owners={"semio-hub-"+o:o for o in SPLIT};folders={"stdio-media":"🎵️media","stdio-video":"🎬️video","stdio-binary":"🔢️binary","stdio-bim":"🏠️bim"}
for n,o in owners.items():
    i=names.index(n);p=H+"🧩️extensions/"+folders[o]+"/📦️packages/🦀️rust/Cargo.toml";old=block(n,sorted(set(re.findall(r'^ "([^"]+)",$',blocks[i],re.M))))
    if old!=blocks[i]:sys.exit("the lock's block of "+n+" has another form")
    blocks[i]=block(n,deps(p))
for m in made:
    n=re.search(r'^name = "([^"]+)"',read(m+"/Cargo.toml"),re.M)[1];blocks.append(block(n,deps(m+"/Cargo.toml")))
last=blocks.index(next(x for x in blocks if not x.endswith("\n\n"))) if any(not x.endswith("\n\n") for x in blocks) else None
if last is not None:blocks[last]=blocks[last].rstrip("\n")+"\n\n"
order=lambda x:(re.match(r'name = "([^"]+)"',x)[1],[int(v) if v.isdigit() else v for v in re.split(r"[.+-]",re.search(r'version = "([^"]+)"',x)[1])][:3] and 0)
blocks.sort(key=order);write("🌎️hub/Cargo.lock",(head+"[[package]]\n"+"[[package]]\n".join(blocks)).rstrip("\n")+"\n")
held=read("📋️build-owners.json",LIVE);listed=json.loads(held)
if json.dumps(listed,ensure_ascii=False,indent=2)+"\n"!=held:sys.exit("the owner list has another form")
at=[x["name"] for x in listed["owners"]].index("semio-hub-stdio-bmp-registration")+1
listed["owners"][at:at]=[{"name":re.search(r'^name = "([^"]+)"',read(m+"/Cargo.toml"),re.M)[1],"root":m,"manifest":m+"/Cargo.toml","packages":[]} for m in made]
write("📋️build-owners.json",json.dumps(listed,ensure_ascii=False,indent=2)+"\n")
if os.path.exists(S):
    if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
    shutil.rmtree(S)
os.makedirs(S+"/base");bases={}
for folder,_,files in os.walk(W):
    for f in files:
        p=os.path.relpath(folder+"/"+f,W)
        if p=="run.ts" or p.startswith("✏️s/"):continue
        new=open(W+"/"+p,"rb").read();held=open(p,"rb").read() if os.path.exists(p) else None
        if new==held:continue
        bases[p]=hashlib.sha256(held).hexdigest() if held is not None else None
        if held is not None:open(S+"/base/"+bases[p],"wb").write(held)
        os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);open(S+"/tree/"+p,"wb").write(new)
json.dump({"version":1,"id":NAME,"lane":"agent","title":"Stdio media, video, binary and bim compile each format's apps in a crate of their own, as image does","bases":dict(sorted(bases.items())),"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),"files, longest path",max(map(len,bases)));print("\n".join(("new  " if v is None else "edit ")+k for k,v in sorted(bases.items())))
