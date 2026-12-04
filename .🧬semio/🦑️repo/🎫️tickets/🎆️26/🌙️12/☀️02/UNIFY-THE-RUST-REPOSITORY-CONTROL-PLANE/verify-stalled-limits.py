"""💽️ Exercise a limits read against the attached shared volume without modifying it."""
from pathlib import Path
import tempfile,sys,json,subprocess,signal,time,concurrent.futures,os
ticket=Path(__file__).resolve().parent
g=ticket/'🗑️generated';binary=Path(os.environ.get('SEMIO_LIMITS_TEST_BINARY',str(g/'cs/limits-stdio/repo')))
checkout=next(p for p in ticket.parents if (p/'Cargo.toml').exists())
parent=checkout/'.cache/b/g'
assert ' on '+str(parent/'m')+' (' in subprocess.check_output(['mount'],text=True)
def observe(interrupt):
    with tempfile.TemporaryDirectory(dir=g) as directory:
        output=Path(directory)/'body'
        data=json.dumps(dict(version=1,paths=['m'],output=str(output))).encode()
        with subprocess.Popen([binary,'--inventory-limit-sources-v1'],cwd=parent,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as p:
            try:
                p.stdin.write(data+b' '*(2*1024*1024));p.stdin.close()
                if interrupt:
                    time.sleep(.6)
                    if p.poll() is None:p.send_signal(signal.SIGINT)
                start=time.monotonic();rc=p.wait(timeout=12)
                row=dict(interrupt=interrupt,status=rc,elapsedMs=round((time.monotonic()-start)*1000),spool=output.exists(),stdout=p.stdout.read().decode())
                print(row,file=sys.stderr,flush=True)
                assert rc in ([130,0] if interrupt else [75,0])
                if rc:assert not row['spool'] and not row['stdout']
                return row
            finally:
                if p.poll() is None:p.kill()
                p.wait()
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    print(json.dumps(list(pool.map(observe,[True,False]))))
