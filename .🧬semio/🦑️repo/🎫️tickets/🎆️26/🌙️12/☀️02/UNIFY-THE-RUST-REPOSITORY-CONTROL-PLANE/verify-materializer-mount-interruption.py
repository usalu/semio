"""🔬️ Compare an actual interrupted mount read and an operator interrupt in the native source materializer."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json,signal,subprocess,sys,tempfile,time
ticket=Path(__file__).resolve().parent
checkout=next(root for root in ticket.parents if (root/"Cargo.toml").exists())
binary=Path(sys.argv[1]).resolve(strict=True)
base=checkout/".cache/b/d"
mount=base/"m"
assert " on "+str(mount)+" (" in subprocess.check_output(["mount"],text=True)
name="m/j/a1806829b71d992496b2/node_modules/typescript/lib/typescript.js"
expected="0"*64
def measure(interrupt):
    with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated/art") as tmp:
        target=Path(tmp)/"snap.json"
        request=dict(version=1,root=str(base),entry=name,output=str(target),files=[dict(path=name,sha256=expected,imports={})])
        with subprocess.Popen([binary,"--materialize-source-closure-v1"],cwd=base,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as child:
            try:
                child.stdin.write(json.dumps(request).encode());child.stdin.close()
                started=time.monotonic()
                signalled=False
                if interrupt:
                    time.sleep(.25)
                    if child.poll() is None:
                        child.send_signal(signal.SIGINT);signalled=True
                status=child.wait(timeout=15)
                return dict(interrupt=interrupt,signalled=signalled,status=status,seconds=round(time.monotonic()-started,3),receipt=bool(child.stdout.read()),output=target.exists())
            finally:
                if child.poll() is None:child.kill()
                child.wait()
with ThreadPoolExecutor(max_workers=2) as pool:
    results=list(pool.map(measure,[False,True]))
print(json.dumps(results),flush=True)
for r in results:
    assert r["status"] in ([0,130] if r["signalled"] else [0,75])
    assert (r["status"]==0)==r["receipt"]==r["output"]
