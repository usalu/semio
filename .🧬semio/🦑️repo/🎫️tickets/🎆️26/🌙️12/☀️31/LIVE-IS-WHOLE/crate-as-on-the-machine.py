"""🔬️ For a check only: lays the missing source files a crate's root names, or with --all every file below <folder> that differs, as they are on the author's machine at this moment, over live as a CHECK-ONLY stage. Lands nothing; says every sum. Usage, from the checkout root: python3 -I crate-as-on-the-machine.py <stage> <machine> <root file> [--root]; with --root the root file itself is taken from the machine too"""
import base64,glob,hashlib,importlib.util as iu,json,os,posixpath,re,shutil,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
n,M,R=sys.argv[1:4];S=os.path.expanduser("~/.local/share/semio/")+n;"CHECK-ONLY" in n or sys.exit("only for CHECK-ONLY stages");shutil.rmtree(S,ignore_errors=True);os.makedirs(S+"/tree");B={};h=lambda b:hashlib.sha256(b).hexdigest();T={}
def rd(P):
    r=next((x for x in(m.read(M,P,timeout=30) for _ in range(4)) if x),None) or sys.exit(M+" gives no clean answer")
    for p in P:
        if "base64" not in r[p]:print("NOT THERE EITHER:",p[-90:]);continue
        b=base64.b64decode(r[p]["base64"]);l=h(open(p,"rb").read()) if os.path.isfile(p) else None;T[p]=b
        if l!=h(b):os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);open(S+"/tree/"+p,"wb").write(b);B[p]=l
        print(h(b)[:8],"live",(l or "none")[:8],time.strftime("%T",time.localtime(r[p]["mtimeMs"]/1000)),p[-90:])
if "--root" in sys.argv:rd([R])
else:T[R]=open(R,"rb").read()
seen=set()
for _ in range(8):
    need=set()
    for p,b in list(T.items()):
        if p in seen or not p.endswith(".rs"):continue
        seen.add(p)
        for a in re.findall(r'(?:#\[path *= *"|include\w*!\(\s*")([^"]+)"',b.decode()):
            f=posixpath.normpath(posixpath.join(posixpath.dirname(p),a))
            if f not in T and not os.path.exists(f):need.add(f)
    if not need:break
    rd(sorted(need))
json.dump({"version":1,"id":n[:-6],"lane":"agent","title":"check only","after":[],"deletes":[],"bases":B},open(S+"/stage.json","w"),ensure_ascii=False);print(len(B),"files over live")
