"""🧪 Physical oracle for Stage proof cleanup after success, failure and writer contention."""

from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from stage_proof_cleanup import stage_proofs

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
generated = ticket/"🗑️generated"
environment = dict(os.environ, SEMIO_LAND_CACHE=str(root/".cache/l"))
overlay_base = next(path for path in (root/".cache/l/o").iterdir()
                    if path.is_dir() and Path(str(path)+".checkout").is_file()
                    and json.loads(Path(str(path)+".checkout").read_bytes())["root"]==str(root))
command = ["repo","--lang=en","tools","exec","--light","bun","--",
           ticket/"retire-closed-stage-proof-overlays.ts","-"]


def expected(stage):
    value = hashlib.sha256(str(stage).encode()).hexdigest()[:6]
    return overlay_base/("st-proof-"+value)


def attempt(stage):
    return subprocess.run(command,cwd=root,env=environment,
                          input=json.dumps([{"stage":str(stage)}]),text=True,capture_output=True,timeout=45)


@contextmanager
def independent_lock(path):
    with path.open("a+b") as held:
        if os.name=="nt":
            import msvcrt
            held.seek(0)
            msvcrt.locking(held.fileno(),msvcrt.LK_NBLCK,1)
            try:
                yield
            finally:
                held.seek(0)
                msvcrt.locking(held.fileno(),msvcrt.LK_UNLCK,1)
        else:
            import fcntl
            fcntl.flock(held,fcntl.LOCK_EX|fcntl.LOCK_NB)
            try:
                yield
            finally:
                fcntl.flock(held,fcntl.LOCK_UN)


class FixtureFailure(Exception):
    pass


for fail in (False,True):
    try:
        with stage_proofs(root) as proofs, tempfile.TemporaryDirectory(prefix="sl-",dir=generated) as scratch:
            stage = Path(scratch)/"en"
            stage.mkdir()
            overlay = expected(stage)
            mirror = Path(str(overlay)+".real")
            for path in (overlay,mirror):
                path.mkdir()
                (path/"sentinel").write_bytes(b"owned stage")
            proof = {"stage":str(stage)}
            assert attempt(stage).returncode!=0 and (overlay/"sentinel").is_file()
            proofs.append(proof)
            stage.rmdir()
            with independent_lock(Path(str(overlay)+".lock")):
                blocked = attempt(stage)
                assert blocked.returncode!=0 and json.loads(blocked.stdout.splitlines()[-1])["skipped"]==[str(overlay)]
                assert (overlay/"sentinel").read_bytes()==b"owned stage"
            if fail:
                raise FixtureFailure("original oracle refusal")
    except FixtureFailure as error:
        assert fail and str(error)=="original oracle refusal" and not getattr(error,"__notes__",[])
    else:
        assert not fail
    assert not overlay.exists() and not mirror.exists()
print(json.dumps({"success":"retired","failure":"retired with original error","liveInput":"protected","liveWriter":"protected"}))
