"""🧪 Run staged exact sweep against owned symlink and refusal fixtures."""
from pathlib import Path
from tempfile import TemporaryDirectory
import os,subprocess,shutil
from zipfile import ZipFile
T=Path(__file__).resolve().parent
with TemporaryDirectory(prefix="replica-sweep-",dir=T/"🗑️generated") as d:
 out=Path(d);source=out/"sweep.ts"
 subprocess.run(["repo","tools","exec","--light","python","--",str(T/"build-replica-safe-sweep-dec14.py"),str(source)],check=True)
 shutil.copyfile(T/"replica-safe-sweep-dec14.test.ts",out/"sweep.test.ts")
 env={**os.environ,"SWEEP_SOURCE":str(source)}
 fixed=source.read_text()
 with ZipFile(T/"🗑️generated/wgpu-typed-download-batch-contract-dec13-runner-dec14-dependencies-peer.zip") as z:
  source.write_bytes(z.read("peer/9fb639430714ede4a38418e9be64531ff3286f13e401ff3adce5645370b9f4bd"))
 before=subprocess.run(["repo","tools","exec","--light","bun","--","test","./sweep.test.ts","-t","real displaced symlink"],cwd=out,env=env,capture_output=True,text=True)
 print("before exit",before.returncode,flush=True)
 assert before.returncode!=0 and "Expected" in before.stdout+before.stderr,(before.stdout,before.stderr)
 source.write_text(fixed)
 subprocess.run(["repo","tools","exec","--light","bun","--","test","./sweep.test.ts"],cwd=out,env=env,check=True)
