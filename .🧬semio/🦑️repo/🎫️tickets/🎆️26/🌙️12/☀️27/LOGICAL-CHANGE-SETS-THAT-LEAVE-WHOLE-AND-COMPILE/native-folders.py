"""🦀️ Two source folders for building the program `repo` on a worker with `cargo carried --action=build --configuration=release`: <name>-old from live and <name>-new from live with a stage over it, both from the same bytes of live, so they differ in the stage only. Each holds what crate-folder.py lays for the program's crate and, in addition, every file its source digest covers (`native_sources` of 🩺️attest/🧬️code: all .rs, Cargo.toml and .json below 🧰️framework without tests and fixtures, and the four files of the root). rust-toolchain.toml is among them: without it the build script climbs into the worker's own checkout. Prints both digests, computed as the program computes its own, and says so when live moved while the folders were laid.
Usage: python3 -I native-folders.py <stage> <name>"""
import ctypes,hashlib,json,os,shutil,subprocess,sys
C=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";H=os.path.expanduser("~/.local/share/semio/");stage,name=sys.argv[1:3];os.chdir(R)
SKIP={"🧪️tests","🧫️fixtures","target","node_modules","🗑️generated",".cache",".git"};FOREIGN={"📋️project.json","📋️build-owners.json","🔒️dependencies.json","package.json"};ROOT=["Cargo.toml","Cargo.lock","rust-toolchain.toml",".cargo/config.toml"]
lib=ctypes.CDLL(None,use_errno=True)
def sources(top):
    """🗂️ The files the digest covers, as `native_sources` walks them."""
    out=[f for f in ROOT if os.path.isfile(os.path.join(top,f))]
    for a,ds,fs in os.walk(os.path.join(top,"🧰️framework")):
        ds[:]=[d for d in ds if d not in SKIP and not os.path.islink(os.path.join(a,d))]
        out+=[os.path.relpath(os.path.join(a,f),top) for f in fs if not os.path.islink(os.path.join(a,f)) and (f.endswith(".rs") or f=="Cargo.toml" or f.endswith(".json") and f not in FOREIGN and not f.startswith("tsconfig"))]
    return sorted(out,key=lambda p:p.encode())
def digest(top):
    """🔏️ The digest as `native_digest` computes it."""
    h=hashlib.sha256()
    for p in sources(top):b=open(os.path.join(top,p),"rb").read();h.update(f"{p}\0{len(b)}\0".encode());h.update(b)
    return h.hexdigest()
def clone(a,b):
    os.makedirs(os.path.dirname(b),exist_ok=True)
    if os.path.lexists(b):os.unlink(b)
    if lib.clonefile(a.encode(),b.encode(),0):shutil.copyfile(a,b)
old,new=(H+name+x+"-folder" for x in("-old","-new"));bases=json.load(open(H+stage+"/stage.json",encoding="utf8"));T=H+stage+"/tree/"
assert not bases.get("deletes") and not os.path.exists(old) and not os.path.exists(new)
sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
moved=[p for p,b in bases["bases"].items() if sha(R+p)!=b]
if moved:print("STOP: live moved under the stage:",moved);sys.exit(1)
r=subprocess.run([sys.executable,"-I",C+"/crate-folder.py",".","semio-framework-repo-cli",new,"--stage="+stage],capture_output=True,text=True)
print(r.stdout[-700:]);
if r.returncode:print(r.stderr[-700:]);sys.exit(6)
have=set(sources(R));laid=[os.path.relpath(os.path.join(a,f),new) for a,_,fs in os.walk(new) for f in fs]
for p in have:
    if p not in bases["bases"]:clone(R+p,os.path.join(new,p))
for p in set(laid)|have:
    if p not in bases["bases"]:clone(os.path.join(new,p),os.path.join(old,p))
for p,b in bases["bases"].items():
    clone(T+p,os.path.join(new,p))
    if b:clone(R+p,os.path.join(old,p))
diff=[p for p in set(sources(old))|set(sources(new)) if sha(os.path.join(old,p))!=sha(os.path.join(new,p))]
print(len(sources(new)),"files under the digest;",len(diff),"differ between old and new, all of the stage:",set(diff)<=set(bases["bases"]));print("digest old",digest(old));print("digest new",digest(new));print("digest live now",digest(R),"(same as old: nothing moved meanwhile)")
