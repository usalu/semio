"""🔒️ Compare actual script and Rust physical lock owners on one private file."""
import importlib.util,json,shutil,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("lock_law",T/"verify-capacity-lock-cross-process.py");model=importlib.util.module_from_spec(spec);spec.loader.exec_module(model)
rust=Path(sys.argv[1]).resolve(strict=True);bun=shutil.which("bun");assert bun
with tempfile.TemporaryDirectory(prefix="cap-interop-",dir=T/"🗑️generated") as temp:
 root=Path(temp)/"ledger";init=subprocess.run([str(rust),"--init",str(root)],capture_output=True,timeout=10);assert init.returncode==0,init.stderr
 a=model.Actor([str(rust)],root);b=model.Actor([bun,str(T/"capacity-physical-script-actor.mjs")],root)
 try:
  assert a.ready["ready"] and b.ready["ready"]
  assert a.call("acquire")=="acquired" and b.call("acquire")=="busy"
  assert a.call("release")=="released" and b.call("acquire")=="acquired"
  assert a.call("acquire")=="busy" and b.call("release")=="released" and a.call("acquire")=="acquired"
  assert a.call("release")=="released"
 finally:a.close();b.close()
print(json.dumps({"version":1,"rustBlocksScript":True,"scriptBlocksRust":True,"releaseObserved":True,"platform":sys.platform}))
