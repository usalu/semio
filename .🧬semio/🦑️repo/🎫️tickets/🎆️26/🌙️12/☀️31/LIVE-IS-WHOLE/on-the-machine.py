"""🔭️ Reads named files on a machine over the mesh and says for each whether it equals live; a different text is saved. Reads only. Usage, from the checkout root: python3 -I on-the-machine.py <machine> <folder for the texts> <path…>"""
import base64,glob,hashlib,importlib.util as iu,os,sys
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
M,O,P=sys.argv[1],sys.argv[2],sys.argv[3:];r=m.read(M,P,timeout=20)
if r is None:print(M,"no clean answer");sys.exit(1)
for p in P:
    x=r[p];l=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
    if x.get("error") or "base64" not in x:print(M,x.get("error") or "absent",p[-80:]);continue
    if x["sha256"]==l:print(M,"= live",p[-80:]);continue
    n=f"{O}/{M}-{hashlib.sha256(p.encode()).hexdigest()[:6]}";os.makedirs(O,exist_ok=True);open(n,"wb").write(base64.b64decode(x["base64"]));print(M,"DIFFERS",x["sha256"][:8],"live",(l or "none")[:8],n,p[-80:])
