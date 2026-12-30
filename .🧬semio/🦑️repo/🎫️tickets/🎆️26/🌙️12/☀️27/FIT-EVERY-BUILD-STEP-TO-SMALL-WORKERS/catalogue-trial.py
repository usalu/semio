"""🧪 The installed `repo` against the repaired operation catalogue, against live's, and against a really changed contract (the control that must be seen as stale). The self reinstall is switched off: nothing can be started."""
import json,os,re,subprocess,shutil
H=os.path.expanduser("~");T=os.path.dirname(os.path.abspath(__file__));M=H+"/.local/share/semio/bounded-mirrors/";D=H+"/.local/share/semio/"
B=D+"repo/g/"+json.load(open(D+"repo/current.json"))["generation"]+"/repo"
b=open(B,"rb").read()
for m in re.finditer("⚙️operations".encode(),b):print("in the program:",re.sub(r"[^\w/.🗜️⚙️🏗️🔣️📚️ -]+"," ",b[max(0,m.start()-30):m.end()+70].decode("utf8","ignore"))[:150])
C="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json"
S=D+"catalogue-control-CHECK-ONLY-stage";os.makedirs(S+"/tree/"+os.path.dirname(C),exist_ok=True)
d=json.load(open(H+"/Documents/semio/"+C));d["controlOfTheTrial"]={"const":"a behavioural change"};json.dump(d,open(S+"/tree/"+C,"w"),ensure_ascii=False)
json.dump({"version":1,"id":"catalogue-control-CHECK-ONLY-stage","lane":"agent","title":"never land","bases":{C:"0"*64},"deletes":[]},open(S+"/stage.json","w"))
env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_REPO_CHANGES":"off","SEMIO_LAND_REMOTE":"never","SEMIO_LAND_RUST_REMOTE":"never","LANG":"en_US.UTF-8"}
env.pop("SEMIO_WORKSPACE_ROOT",None)
stages={"repair":"operation-catalogue-repair-stage","live":"journal-live-control-CHECK-ONLY-stage","control":"catalogue-control-CHECK-ONLY-stage"}
print(subprocess.run(["python3","-I",T+"/trial-59-41/trial-mirror.py",S,M+stages["control"]],capture_output=True,text=True).stdout[-150:])
plain=["package.json","📋️project.json","🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json",C,"🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json"]
def real(path):
    if os.path.islink(path):
        source=os.path.realpath(path);os.unlink(path)
        shutil.copy2(source,path)
def unlinked(root,path):
    at=root
    for part in path.split("/")[:-1]:
        at+="/"+part
        if os.path.islink(at):
            source=os.path.realpath(at);os.unlink(at);os.mkdir(at)
            for name in os.listdir(source):os.symlink(source+"/"+name,at+"/"+name)
    real(root+"/"+path)
for s in stages.values():
    for f in plain:unlinked(M+s,f)
print("control differs:",open(M+stages["control"]+"/"+C,encoding="utf8").read()!=open(M+stages["live"]+"/"+C,encoding="utf8").read())
calls=[["--version"],["--help"],["land","--help"],["run","--help"],["cargo","--help"],["cargo","tree","--help"],["cargo","metadata","--no-deps","--format-version=1","--manifest-path","nowhere/Cargo.toml"],["exec","rustc","--","--version"],["capacity","status","--json"],["leases","status","--json"],["land","status"],["cargo","metadata","--no-deps","--format-version=1"],["tools","list"]]
stale=re.compile(r"contract or schema version|older than the checkout|stale.binary|not found at|[Mm]ismatch")
before=os.stat(D+"repo/reinstall-last.json").st_mtime,os.stat(D+"repo/reinstall-run.log").st_mtime
for c in calls:
    row=[]
    for k,s in stages.items():
        try:r=subprocess.run([B,*c],cwd=M+s,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,errors="replace",timeout=90);row.append((k,r.returncode,len(r.stdout),bool(stale.search(r.stderr+r.stdout)),re.sub(r"\s+"," ",r.stderr)[:170]))
        except subprocess.TimeoutExpired:row.append((k,"over 90 s",0,None,""))
    print(" ".join(c));[print("   ",x) for x in row]
print("reinstall files untouched:",before==(os.stat(D+"repo/reinstall-last.json").st_mtime,os.stat(D+"repo/reinstall-run.log").st_mtime))
