"""🍎 Preserve consumer paths while compressing verified idle ticket executables."""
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
from tempfile import TemporaryDirectory
import time

sys.dont_write_bytecode=True
from cross_target_cache import cache_lock

assert sys.platform=="darwin" and set(sys.argv[1:])<={"--apply","--one-hour","--forty-five-minutes","--entry-duplicates","--log-witnesses","--previous-releases","--historical-proofs"}
assert not ("--one-hour" in sys.argv[1:] and "--forty-five-minutes" in sys.argv[1:])
apply="--apply" in sys.argv[1:]
generated=Path(__file__).resolve().parent/"🗑️generated"
source=generated/"cs"
entry=generated/"entry/debug"
entry_duplicates="--entry-duplicates" in sys.argv[1:]
logs="--log-witnesses" in sys.argv[1:]
previous_releases="--previous-releases" in sys.argv[1:]
historical_proofs="--historical-proofs" in sys.argv[1:]
assert sum((entry_duplicates,logs,previous_releases,historical_proofs))<=1
lock=source/".transparent-executable-compression.lock"
age=45 if "--forty-five-minutes" in sys.argv[1:] else 60 if "--one-hour" in sys.argv[1:] else 120
threshold=time.time_ns()-age*60*1_000_000_000
protected={"342dafc50cde","726d8ad54814","d19beaa79d90","4ffb89734622","f5421b3188bd","87c3c773"}
desired=5*2**30
compression_flag=0x20


def free():
    return shutil.disk_usage(generated).free


def identity(path):
    row=path.lstat()
    return row.st_dev,row.st_ino,row.st_mode,row.st_uid,row.st_gid,row.st_mtime_ns,row.st_ctime_ns,row.st_size,row.st_nlink,row.st_flags


def bytes_digest(path):
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()


def metadata(path):
    row=path.lstat()
    names=subprocess.check_output(["/usr/bin/xattr",str(path)],text=True,timeout=10).splitlines()
    internal=("com.apple.ResourceFork","com.apple.decmpfs") if row.st_flags&compression_flag else ()
    attributes={name:subprocess.check_output(["/usr/bin/xattr","-px",name,str(path)],timeout=10)
        for name in names if name not in internal}
    acl=subprocess.check_output(["/bin/ls","-lde",str(path)],text=True,timeout=10).splitlines()[1:]
    return row.st_mode,row.st_uid,row.st_gid,row.st_mtime_ns,row.st_size,attributes,acl


def idle(path):
    open_files=subprocess.run(["/usr/sbin/lsof","-t","--",str(path)],capture_output=True,timeout=15)
    if open_files.returncode!=1 or open_files.stdout or open_files.stderr:
        return False
    running=subprocess.check_output(["/bin/ps","-axo","command="],text=True,timeout=10)
    identity=str(path if logs else path.parent)
    return not any(identity in command for command in running.splitlines())


def signed(path):
    return subprocess.run(["/usr/bin/codesign","--verify",str(path)],capture_output=True,timeout=10).returncode==0


assert source==source.resolve(strict=True)
lock.mkdir()
before=free()
scanned=0
guards=ExitStack()
try:
    equivalent={}
    if entry_duplicates:
        for name in (".cargo-artifact-lock",".cargo-build-lock",".cargo-lock"):
            guard=entry/name
            assert guard.resolve(strict=True)==guard and stat.S_ISREG(guard.lstat().st_mode)
            guards.enter_context(cache_lock(guard))
        manifest=generated/"routes/99f03212fd14-copy-on-write-inputs.json"
        for row in json.loads(manifest.read_bytes()):
            path=generated/row["path"]
            if path.parent!=entry/"deps" or not re.fullmatch(r"repo-[a-f0-9]{16}",path.name):
                continue
            witness=generated/row["frozen"]
            assert witness.parent.parent==source and witness.resolve(strict=True)==witness and witness.name=="repo"
            expected=row["sha256"]
            assert re.fullmatch(r"[a-f0-9]{64}",expected) and witness.parent.name.endswith(expected[:12])
            if witness.lstat().st_flags&compression_flag and bytes_digest(witness)==expected:
                equivalent[path]=expected
    release_digests={}
    if previous_releases:
        protected_cuts={"99f03212fd14","6eb4b878316c","cfc0b5c09aaf"}
        for platform,leaf in (("linux","repo"),("windows","repo.exe")):
            for path in (generated/(platform+"-release")).glob("*/*/"+leaf):
                cut=path.parent.parent.name
                if not re.fullmatch(r"[a-f0-9]{12}",cut) or cut in protected_cuts:
                    continue
                receipt=generated/"routes"/(cut+"-"+platform+"-subject.json")
                if not receipt.is_file():
                    continue
                document=json.loads(receipt.read_bytes())
                digest=document.get("sha256")
                if document.get("binary")==str(path) and re.fullmatch(r"[a-f0-9]{64}",digest or "") and path.parent.name==digest[:16]:
                    release_digests[path]=digest
        for path in (generated/"accepted").glob("*/repo"):
            receipt=path.with_name("release-source.json")
            if not receipt.is_file() or receipt.is_symlink():
                continue
            document=json.loads(receipt.read_bytes())
            digest=document.get("binary",{}).get("sha256","")
            if document.get("source","")[:12] not in protected_cuts and re.fullmatch(r"[a-f0-9]{64}",digest) and path.parent.name.startswith(digest[:16]+"-"):
                release_digests[path]=digest
    choices=equivalent if entry_duplicates else release_digests if previous_releases else source.glob("*/repo")
    if logs:
        choices=(p for p in (generated/"routes").iterdir() if p.suffix in (".log",".jsonl",".serial"))
    if historical_proofs:
        choices=[generated/name/"repo" for name in (
            "admission-deadline/960f8fb1b705","warm-user-runtime/2e6938a0a41c","implementation-facts/b239dc5ecf34",
            "native-current-integrated/ec07f10152c3","native-registry-integrated/a5ddf3ffea9d","ct/18ef7c70d06a",
            "cas-status/9c2ae30042c36cefcdca5f68eb136b9ec0098acb3b9ec87340aeb8d1f4f68929",
        )]
    candidates=sorted(choices,key=lambda path:path.lstat().st_mtime_ns)
    for path in candidates:
        info=path.lstat()
        match=re.search(r"([a-f0-9]{12})$",path.parent.name)
        tag=equivalent[path][:12] if entry_duplicates else release_digests[path][:12] if previous_releases else match[1] if match else None
        if historical_proofs:
            tag=path.parent.name[:12]
        if (not logs and (not tag or any(tag.startswith(prefix) for prefix in protected))) or path.resolve(strict=True)!=path or not stat.S_ISREG(info.st_mode):
            continue
        minimum_size=1*2**20 if logs else 8*2**20
        if info.st_nlink!=1 or info.st_flags or info.st_size<=minimum_size or info.st_mtime_ns>=threshold or not idle(path):
            continue
        expected=bytes_digest(path)
        check_signature=not logs and (not previous_releases or path.is_relative_to(generated/"accepted"))
        if not logs and (not expected.startswith(tag) or entry_duplicates and expected!=equivalent[path]
                         or previous_releases and expected!=release_digests[path] or check_signature and not signed(path)):
            continue
        scanned+=1
        if not apply:
            print(json.dumps({"path":str(path.relative_to(generated)),"sha256":expected,"allocatedBytes":info.st_blocks*512}),flush=True)
            continue
        if free()>=desired:
            break
        original=identity(path)
        facts=metadata(path)
        with TemporaryDirectory(dir=source,prefix="packed-cli-") as directory:
            copy=Path(directory)/"repo"
            subprocess.run(["/usr/bin/ditto","--noclone","--hfsCompression",str(path),str(copy)],check=True,timeout=40)
            packed=copy.lstat()
            if packed.st_blocks>=info.st_blocks*0.9 or packed.st_flags!=compression_flag:
                continue
            if metadata(copy)!=facts or bytes_digest(copy)!=expected or check_signature and not signed(copy):
                continue
            if identity(path)!=original or not idle(path):
                continue
            start=free()
            os.replace(copy,path)
            assert bytes_digest(path)==expected and metadata(path)==facts and (not check_signature or signed(path))
            print(json.dumps({"path":str(path.relative_to(generated)),"sha256":expected,"blocksBefore":info.st_blocks,
                "blocksAfter":packed.st_blocks,"replaceFreeDelta":free()-start,"free":free()}),flush=True)
finally:
    guards.close()
    lock.rmdir()
print(json.dumps({"applied":apply,"scanned":scanned,"freeBefore":before,"freeAfter":free()}),flush=True)
