"""🔬️ Observe a real source worker during an unavailable mounted dependency read."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json,signal,subprocess,sys,time

ticket=Path(__file__).resolve().parent
checkout=next(root for root in ticket.parents if (root/'Cargo.toml').exists())
binary=Path(sys.argv[1]).resolve(strict=True)
relative=Path('j/a1806829b71d992496b2/node_modules/typescript/lib/typescript.js')
mount=checkout/'.cache/b/d/m'
assert ' on '+str(mount)+' (' in subprocess.check_output(['mount'],text=True)

def probe(stop):
    with subprocess.Popen([binary,'--inventory-source-digests-v1'],cwd=mount.parent,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as child:
        try:
            child.stdin.write(json.dumps({'version':1,'paths':['m/'+relative.as_posix()]}).encode()+b' '*1048576)
            child.stdin.close()
            start=time.monotonic()
            if stop:
                time.sleep(.2)
                if child.poll() is None:child.send_signal(signal.SIGINT)
            result=child.wait(timeout=12)
            body=child.stdout.read()
            assert result in ((130,0) if stop else (75,0))
            if result:assert not body
            else:assert json.loads(body)=={'version':1,'digests':[None]}
            return dict(interrupted=stop,status=result,elapsed=round(time.monotonic()-start,3),receipt=bool(body))
        finally:
            if child.poll() is None:child.kill()
            child.wait()
with ThreadPoolExecutor(max_workers=2) as pool:print(json.dumps(list(pool.map(probe,[True,False]))))
