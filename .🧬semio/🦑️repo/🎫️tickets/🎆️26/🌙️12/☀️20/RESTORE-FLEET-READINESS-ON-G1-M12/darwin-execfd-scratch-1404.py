"""🔬 Probe local Darwin executable-descriptor interfaces using system fixtures."""

import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
assert os.uname().sysname == "Darwin"
root = Path(tempfile.mkdtemp(prefix="execfd-", dir=generated))
candidate = root / "c"
replacement = root / "r"
for source, target in ((Path("/usr/bin/true"), candidate), (Path("/usr/bin/false"), replacement)):
    info = source.stat()
    assert stat.S_ISREG(info.st_mode) and info.st_size < 1024 * 1024
    shutil.copyfile(source, target)
    target.chmod(0o500)
original = hashlib.sha256(candidate.read_bytes()).hexdigest()
different = hashlib.sha256(replacement.read_bytes()).hexdigest()
assert original != different
assert subprocess.run([candidate], timeout=3).returncode == 0
assert subprocess.run([replacement], timeout=3).returncode == 1
with candidate.open("rb") as stream:
    descriptor = stream.fileno()
    before = os.fstat(descriptor)
    os.replace(replacement, candidate)
    assert os.fstat(descriptor).st_ino == before.st_ino and candidate.stat().st_ino != before.st_ino
    assert hashlib.sha256(stream.read()).hexdigest() == original
    assert hashlib.sha256(candidate.read_bytes()).hexdigest() == different
    assert subprocess.run([candidate], timeout=3).returncode == 1
    try:
        execfd = subprocess.run([f"/dev/fd/{descriptor}"], pass_fds=(descriptor,), timeout=3).returncode
        observation = {"exitCode": execfd}
    except OSError as error:
        observation = {"errno": error.errno, "code": errno.errorcode.get(error.errno)}
lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
data = {
    "os": os.uname().release,
    "architecture": os.uname().machine,
    "libSystemSymbols": {name: hasattr(lib, name) for name in ("fexecve", "execveat", "posix_spawn", "execve")},
    "descriptorSpawn": observation,
    "pythonExecveSupportsFd": os.execve in os.supports_fd,
    "originalSha256": original,
    "replacementSha256": different,
    "scope": "scratch Apple system fixtures",
}
with (root/"evidence.json").open("x") as f:
    json.dump(data, f)
print(json.dumps({"directory":root.name, **data}))
