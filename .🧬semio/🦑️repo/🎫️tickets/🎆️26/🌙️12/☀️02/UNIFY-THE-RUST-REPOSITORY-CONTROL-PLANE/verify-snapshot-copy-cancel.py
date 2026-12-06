"""🛑 Signal a running native batch after witnessing physical publication and validate retained files."""
from pathlib import Path
import hashlib,json,os,signal,subprocess,tempfile,time
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
subject=json.loads((generated/"routes/batch-graph-integrated.json").read_text())
binary=Path(subject["path"]);assert hashlib.sha256(binary.read_bytes()).hexdigest()==subject["sha256"]
with tempfile.TemporaryDirectory(dir=generated,prefix="bc-") as raw:
    root=Path(raw);src=root/"s";dst=root/"d";src.mkdir();dst.mkdir()
    content=b"stable snapshot input"*4096
    origin=root/"seed";origin.write_bytes(content)
    names=[f"p{i:04}" for i in range(1024)]
    for name in names:os.link(origin,src/name)
    actor=subprocess.Popen([binary,"--copy-snapshot-files-v1"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    try:
        actor.stdin.write(json.dumps(dict(version=1,source=str(src),target=str(dst),paths=names,retries=3)).encode())
        actor.stdin.close();actor.stdin=None
        deadline=time.monotonic()+15
        while not (dst/names[0]).exists():
            assert time.monotonic()<deadline and actor.poll() is None,"Actor exited before publication witness"
            time.sleep(.0005)
        start=time.monotonic();actor.send_signal(signal.SIGTERM)
        out,err=actor.communicate(timeout=10)
        latency=(time.monotonic()-start)*1000
        assert actor.returncode==130 and not out,(actor.returncode,out,err)
        leaves=list(dst.iterdir());assert 0<len(leaves)<len(names)
        for leaf in leaves:assert leaf.name in names and leaf.read_bytes()==content
        result=dict(sha256=subject["sha256"],completed=len(leaves),requested=len(names),cancelMilliseconds=latency,exit=actor.returncode,privateStages=0)
        (generated/"routes/snapshot-batch-active-cancel.json").write_text(json.dumps(result));print(result)
    finally:
        if actor.poll() is None:actor.kill();actor.wait()
