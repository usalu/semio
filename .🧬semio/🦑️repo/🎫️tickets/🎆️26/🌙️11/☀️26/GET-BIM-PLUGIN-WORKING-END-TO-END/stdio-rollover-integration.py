import hashlib, importlib.util, json, os, tempfile
from pathlib import Path
from unittest.mock import patch
TICKET=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("replay",TICKET/"stdio-storage-replay.py")
m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
previous="20261210T054316062Z-95602-ummi8c"
a,b,c="a"*64,"b"*64,"c"*64
sa,sb="d"*64,"e"*64
sha=hashlib.sha256(b"same").hexdigest()
with tempfile.TemporaryDirectory(dir=TICKET/"🗑️generated") as temporary:
 root=Path(temporary); install=root/"install"; runs=root/".cache/f/runs"/previous; runs.mkdir(parents=True)
 (runs/"run.json").write_text(json.dumps({"id":previous,"state":"failed","exitCode":1}))
 (runs/"output.log").write_text(json.dumps({"state":"starting-registered-replay","route":m.ROUTES[0]})+"\n"+json.dumps({"state":"registered-route-exit","route":m.ROUTES[0],"status":0})+"\n")
 for generation in (a,b,c):
  d=install/"g"/generation; d.mkdir(parents=True); (d/"repo").write_bytes(b"same")
 pointer=install/"current.json"
 def set_pointer(g): pointer.write_text(json.dumps({"generation":g}))
 old=Path.cwd(); os.chdir(root)
 try:
  m.INSTALLATION=install
  for case in ("same","different","race","unverified"):
   set_pointer(a); dispatched=[]
   (install/"g"/b/"release-source.json").write_text(json.dumps({"source":sb,"binary":{"sha256":sha if case!="different" else "0"*64}}))
   def check(args,**kwargs):
    if args[2]==sa: return json.dumps({"state":"ready","generation":a,"binary":str(install/"g"/a/"repo"),"sha256":sha}).encode()
    assert args[2]==sb and Path(args[3])==root/"cuts"/sb[:12] and args[4]==a
    if case=="race": set_pointer(c)
    return json.dumps({"state":"failed" if case=="unverified" else "ready","generation":b,"binary":str(install/"g"/b/"repo"),"sha256":sha}).encode()
   def run(routes,binary,verify,predecessor,*,alone=False):
    assert verify()==install/"g"/a/"repo"; set_pointer(b); chosen=verify(); dispatched.append(chosen)
   try:
    with patch.object(m.subprocess,"check_output",side_effect=check),patch.object(m,"run_routes",side_effect=run): m.resume(previous,sa,str(root/"cuts"/sa[:12]),retry=False)
   except RuntimeError:
    if case=="same": raise
   else:
    if case!="same": raise AssertionError(case+" accepted")
   assert dispatched==([install/"g"/b/"repo"] if case=="same" else [])
   print(case,"passed")
 finally: os.chdir(old)
