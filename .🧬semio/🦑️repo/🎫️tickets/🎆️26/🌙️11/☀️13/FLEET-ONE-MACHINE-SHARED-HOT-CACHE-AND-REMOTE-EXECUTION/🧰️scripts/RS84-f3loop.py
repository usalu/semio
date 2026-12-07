import subprocess,json,os,sys,shutil
# loop: cargo check in the scratch; every file with an unresolved `semio_framework_value` is migrated into the F3b7b stage and the scratch, until the check passes or no progress
X="/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-scratch";S="/Users/ueli/semio-wave-sp/1206/RS76/F3b7b"
H="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403"
G=H+"/../../🗑️generated/RS84/tip-loop"
TC=os.path.expanduser("~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin")
env=dict(os.environ,CARGO_TARGET_DIR="/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-target",CARGO_BUILD_BUILD_DIR="/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-build",CARGO_BUILD_RUSTC=TC+"/rustc",CARGO_BUILD_RUSTC_WRAPPER="",RUSTUP_TOOLCHAIN="nightly-2026-07-20")
crates=sys.argv[1:]
for rnd in range(12):
    r=subprocess.run([TC+"/cargo","check","--offline"]+sum((["-p",c] for c in crates),[])+["--lib","--message-format=json"],cwd=X,env=env,capture_output=True,text=True)
    files=set();other=[];ok=None
    for l in r.stdout.split("\n"):
        try:m=json.loads(l)
        except:continue
        if m.get("reason")=="compiler-message" and m["message"]["level"]=="error":
            sp=m["message"]["spans"];f=os.path.normpath(sp[0]["file_name"]) if sp else ""
            if "semio_framework_value`" in m["message"]["message"] and "cannot find" in m["message"]["message"] or "unresolved import `semio_framework_value`" in m["message"]["message"]:files.add(f)
            else:other.append((m["message"]["message"][:120],f[-60:]))
        if m.get("reason")=="build-finished":ok=m["success"]
    print("round",rnd,"success",ok,"to migrate",len(files),"other errors",len(other))
    for o in other[:8]:print("   ",o)
    if ok or not files:break
    rel=[]
    for f in files:
        p=os.path.relpath(f if os.path.isabs(f) else os.path.join(X,f),X);rel.append(p)
    shutil.rmtree(G,ignore_errors=True)
    subprocess.run(["python3","../precheck/conflicts.py","queue.txt","--tip","F3b7b",*rel,"--out",G],cwd=H,capture_output=True)
    subprocess.run(["python3","../RS84-migrate.py",S,G,*rel],cwd=H)
    for p in rel:
        if os.path.exists(S+"/tree/"+p):os.remove(X+"/"+p);shutil.copyfile(S+"/tree/"+p,X+"/"+p)
