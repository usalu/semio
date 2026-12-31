"""🛂️ Turns the descriptors that workers returned into one stage. Reads <returned>/<cargo package>/descriptor.json and descriptor.semio, finds each package's component folder in the checkout, and refuses a descriptor that is incomplete, belongs to another component, has another role, or was made for another app channel than the pinned one. Writes the stage only when every descriptor given is right; names the components that still have an old one or none. Writes nothing to the checkout.
Usage, from the checkout root: python3 -I descriptors-to-stage.py <returned folder> <stage name> [--check: only say what would happen]"""
import hashlib,json,os,re,subprocess,sys
returned,name=sys.argv[1:3];check="--check" in sys.argv;R=os.getcwd()+"/"
pin=json.load(open("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json",encoding="utf8"))["channelVersion"]
crates={}
for p in subprocess.run(["git","ls-files","-z","--","*🧩️component/📦️packages/🦀️rust/Cargo.toml"],capture_output=True,check=True).stdout.decode("utf8").split("\0"):
    if not p or not os.path.isfile(p):continue
    t=open(p,encoding="utf8").read();one=lambda x:(re.search(x,t) or [None,None])[1]
    pack=one(r'(?ms)^\[package\.metadata\.component\][^\[]*?^package\s*=\s*"([^"]+)"') or one(r'(?m)^component\s*=\s*\{[^}]*package\s*=\s*"([^"]+)"');kind=one(r'(?m)^"?component-kind"?\s*=\s*"([^"]+)"') or one(r'component-kind\s*=\s*"([^"]+)"');n=one(r'(?m)^name\s*=\s*"([^"]+)"')
    if n and pack:crates[n]=(os.path.dirname(os.path.dirname(os.path.dirname(p))),pack,kind)
def fault(j,folder,pack,kind):
    if j.get("descriptorVersion")!=1:return "unknown descriptor version"
    if j.get("packageId")!=pack or (j.get("manifest") or {}).get("pluginId")!=pack.split(":",1)[1]:return f"is the descriptor of {j.get('packageId')}, not of {pack}"
    if j.get("role")!=kind:return f"role {j.get('role')}, the crate says {kind}"
    c=(j.get("executionProtocol") or {}).get("appChannelVersion")
    if c!=pin:return f"made for channel {c}, pinned is {pin}"
def current(folder,pack,kind):
    try:return fault(json.load(open(folder+"/🔣️.json",encoding="utf8")),folder,pack,kind) is None and os.path.getsize(folder+"/🛂️.descriptor.semio")>0
    except (OSError,ValueError):return False
bad=[];new={}
for n in sorted(os.listdir(returned)):
    d=os.path.join(returned,n)
    if not os.path.isdir(d):continue
    if n not in crates:bad.append(f"{n}: no component crate of this name");continue
    try:raw=open(d+"/descriptor.json","rb").read();pair=open(d+"/descriptor.semio","rb").read();j=json.loads(raw)
    except (OSError,ValueError) as e:bad.append(f"{n}: {type(e).__name__} {e}"[:200]);continue
    f=fault(j,*crates[n]) or (None if pair else "empty descriptor.semio")
    if f:bad.append(f"{n}: {f}");continue
    for q,b in((crates[n][0]+"/🔣️.json",raw),(crates[n][0]+"/🛂️.descriptor.semio",pair)):
        if not os.path.isfile(q) or open(q,"rb").read()!=b:new[q]=b
for b in bad:print("REFUSED",b)
rest=[n for n,c in sorted(crates.items()) if not current(*c) and c[0]+"/🔣️.json" not in new]
print(f"channel {pin}; {len(crates)} component crates; {len(new)} files would change; {len(rest)} components still without a current descriptor");print("still to do:",", ".join(rest[:100]))
if bad:sys.exit(1)
if check or not new:sys.exit(0)
S=os.path.expanduser("~/.local/share/semio/")+name
if os.path.exists(S):sys.exit(f"{S} exists already")
for q,b in new.items():
    os.makedirs(os.path.dirname(f"{S}/tree/{q}"),exist_ok=True);open(f"{S}/tree/{q}","wb").write(b)
json.dump({"version":1,"id":name,"lane":"agent","title":f"Descriptors of {len(new)//2} plug-in components, made from their built bytes for app channel {pin}","bases":{q:hashlib.sha256(open(q,"rb").read()).hexdigest() if os.path.isfile(q) else None for q in new},"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print("written",S)
