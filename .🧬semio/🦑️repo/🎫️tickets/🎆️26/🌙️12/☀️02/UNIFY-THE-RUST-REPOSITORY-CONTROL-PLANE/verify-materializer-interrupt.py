"""🧪️ Interrupt real worker output after a partial snapshot is physically visible."""
import hashlib,json,signal,subprocess,sys,tempfile,time
from pathlib import Path
ticket=Path(__file__).resolve().parent
repo=next(p for p in ticket.parents if (p/'Cargo.toml').exists())
module=next(repo.glob('🧰*/🛍*/🦑*/🔨*/📚*/🏗*build/📥*source/🔏*closure/🧱*materialization'))
port=json.loads((module/'🔣️.json').read_bytes())['definitions']['Port']['const']
binary=Path(sys.argv[1]).resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='mit-',dir=ticket/'🗑️generated') as d:
    root=Path(d)
    source=b'x'*(4*1024*1024)
    sha=hashlib.sha256(source).hexdigest()
    rows=[]
    for i in range(12):
        name=f'f{i:02}.ts'
        (root/name).write_bytes(source)
        rows.append(dict(path=name,sha256=sha,imports={}))
    target=root/'snapshot'
    request=dict(version=1,root=str(root),entry=rows[0]['path'],files=rows,output=str(target))
    with subprocess.Popen([binary,port['argument']],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as proc:
        try:
            proc.stdin.write(json.dumps(request).encode());proc.stdin.close()
            until=time.monotonic()+15
            while time.monotonic()<until:
                try:size=target.stat().st_size
                except FileNotFoundError:size=0
                if size>65536:break
                assert proc.poll() is None
                time.sleep(.002)
            assert size>65536
            start=time.monotonic();proc.send_signal(signal.SIGINT)
            status=proc.wait(timeout=2)
            result=dict(status=status,partialBytes=size,waitMs=round((time.monotonic()-start)*1000),retired=not target.exists(),reply=proc.stdout.read().decode())
            print(json.dumps(result),flush=True)
            assert status==130 and result['retired'] and not result['reply']
        finally:
            if proc.poll() is None:proc.kill()
            proc.wait()
