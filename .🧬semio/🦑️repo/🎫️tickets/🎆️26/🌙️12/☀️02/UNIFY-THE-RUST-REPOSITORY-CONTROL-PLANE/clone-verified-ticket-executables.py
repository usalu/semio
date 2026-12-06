"""🪞 Clone identical older executable storage without changing any consumer path."""
from contextlib import ExitStack
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import uuid

sys.dont_write_bytecode = True
from cross_target_cache import cache_lock

args = set(sys.argv[1:])
assert args <= {"--apply"} and sys.platform == "darwin"
apply = "--apply" in args
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
profile = generated / "entry/debug"
routes = generated / "routes"
material = routes / "99f03212fd14-copy-on-write-inputs.json"
rows = json.loads(material.read_bytes())
assert 1 <= len(rows) <= 64


def identity(path):
    item = path.lstat()
    assert stat.S_ISREG(item.st_mode) and path.resolve(strict=True) == path
    return (item.st_dev,item.st_ino,item.st_size,stat.S_IMODE(item.st_mode),item.st_uid,item.st_gid,
            item.st_mtime_ns,item.st_flags,item.st_nlink)


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()


def metadata(path):
    row = identity(path)
    names = subprocess.check_output(["/usr/bin/xattr",str(path)],text=True,timeout=10).splitlines()
    attributes = {name:subprocess.check_output(["/usr/bin/xattr","-px",name,str(path)],timeout=10) for name in names}
    acl = subprocess.check_output(["/bin/ls","-lde",str(path)],text=True,timeout=10).splitlines()[1:]
    return row[0], row[2:8], attributes, acl


def signed(path):
    return subprocess.run(["/usr/bin/codesign","--verify",str(path)],capture_output=True,timeout=10).returncode == 0


with ExitStack() as locks:
    for name in (".cargo-artifact-lock",".cargo-build-lock",".cargo-lock"):
        guard=profile/name
        assert stat.S_ISREG(guard.lstat().st_mode) and guard.resolve(strict=True)==guard
        locks.enter_context(cache_lock(guard))
    paths = [(generated/r["path"],generated/r["frozen"],r["sha256"]) for r in rows]
    for destination, source, sha in paths:
        assert re.fullmatch(r"[a-f0-9]{64}",sha)
        assert source.parent.parent==generated/"cs" and source.name=="repo" and source.parent.name.endswith(sha[:12])
        assert (destination.parent==profile/"deps" and re.fullmatch(r"repo-[a-f0-9]{16}",destination.name)
              or destination.parent.parent==generated/"cs" and destination.name=="repo")
    args = [str(path) for destination, source, _ in paths for path in (destination, source)]
    handles = subprocess.run(["/usr/sbin/lsof","-nP","-F","n","--",*args],capture_output=True,text=True,timeout=30)
    assert handles.returncode in (0,1) and not handles.stderr
    opened = {line[1:] for line in handles.stdout.splitlines() if line.startswith("n")}
    before = shutil.disk_usage(generated).free
    accepted=[]; rejected=[]
    for destination, source, expected in paths:
        previous, retained = identity(destination), identity(source)
        if str(destination) in opened or str(source) in opened or previous[8]!=1 or retained[8]!=1 or previous[1]==retained[1]:
            rejected.append({"path":str(destination.relative_to(generated)),"reason":"held-or-linked"})
            continue
        facts=metadata(destination)
        if facts!=metadata(source) or digest(destination)!=expected or digest(source)!=expected or not signed(source) or not signed(destination):
            rejected.append({"path":str(destination.relative_to(generated)),"reason":"different-metadata-or-byte-proof"})
            continue
        allocated=destination.stat().st_blocks*512
        if apply:
            stage=destination.with_name(destination.name+".clone-"+uuid.uuid4().hex)
            try:
                subprocess.run(["/bin/cp","-c","-p",str(source),str(stage)],check=True,timeout=30)
                assert identity(stage)[1] not in (previous[1],retained[1]) and identity(stage)[8]==1
                assert metadata(stage)==facts and digest(stage)==expected and signed(stage)
                assert identity(destination)==previous and identity(source)==retained and digest(destination)==expected
                os.replace(stage,destination)
            finally:
                stage.unlink(missing_ok=True)
            assert identity(source)==retained and metadata(destination)==facts and digest(destination)==digest(source)==expected
        accepted.append({"path":str(destination.relative_to(generated)),"frozen":str(source.relative_to(generated)),
                         "sha256":expected,"allocatedBytes":allocated})
    after = shutil.disk_usage(generated).free
print(json.dumps({"applied":apply,"freeBefore":before,"freeAfter":after,"cloned":accepted,"skipped":rejected},ensure_ascii=False))
