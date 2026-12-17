"""🗜️ Compact superseded native binaries while preserving their exact bytes."""
from hashlib import file_digest
from pathlib import Path
from subprocess import run
from zipfile import ZIP_DEFLATED, ZipFile
import shutil
import stat

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
inputs=('pc/mounted-test','viewer-paired-image-reference/mounted-test','nd/t')
cache=generated/'dec12-superseded-native-binaries.zip'

def identity(path):
    value=path.lstat()
    assert stat.S_ISREG(value.st_mode) and value.st_nlink==1 and value.st_mode & stat.S_IXUSR
    return value.st_dev,value.st_ino,value.st_size,value.st_mtime_ns

def check_idle(files):
    result=run(['/usr/sbin/lsof','-Fn','--',*map(str,files)],capture_output=True,check=False)
    assert result.returncode==1 and not result.stdout and not result.stderr

files=[generated/name for name in inputs]
check_idle(files)
before=shutil.disk_usage(generated).free
identities=[identity(path) for path in files]
digests=[]
for path in files:
    with path.open('rb') as stream:
        assert stream.read(4) in (b'\xcf\xfa\xed\xfe',b'\xca\xfe\xba\xbe')
        stream.seek(0)
        digests.append(file_digest(stream,'sha256').hexdigest())
with ZipFile(cache,'x',ZIP_DEFLATED,compresslevel=3) as archive:
    for name,path in zip(inputs,files,strict=True):
        archive.write(path,name)
with ZipFile(cache) as archive:
    for name,expected in zip(inputs,digests,strict=True):
        with archive.open(name) as stream:
            assert file_digest(stream,'sha256').hexdigest()==expected
check_idle(files)
assert [identity(path) for path in files]==identities
for path in files:
    path.unlink()
print(f'Host free bytes {before} → {shutil.disk_usage(generated).free}, compact archive {cache.stat().st_size}')
for name,digest in zip(inputs,digests,strict=True):
    print(name,digest)
