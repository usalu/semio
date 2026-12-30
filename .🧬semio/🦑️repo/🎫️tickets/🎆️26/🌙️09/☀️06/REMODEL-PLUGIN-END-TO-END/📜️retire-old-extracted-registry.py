import fcntl
import json
import shutil
import stat
import subprocess
from contextlib import ExitStack
from pathlib import Path

home = Path.home() / ".rb/rc-bdc1/.cache/b/r/m/cargo/home"
registry = home / "registry"
registry_name = "index.crates.io-1949cf8c6b5b557f"
sources = registry / "src" / registry_name
archives = registry / "cache" / registry_name
if any(path.resolve(strict=True) != path for path in (home, registry, sources, archives)):
    raise SystemExit("Private cache path is redirected")

with ExitStack() as locks:
    for marker in (".package-cache-mutate", ".package-cache"):
        path = home / marker
        if not stat.S_ISREG(path.lstat().st_mode):
            raise SystemExit("Cache lock is not an ordinary file")
        handle = locks.enter_context(path.open("rb"))
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)

    packages = list(sources.iterdir())
    if not packages or any(not stat.S_ISDIR(path.lstat().st_mode) or
                           not (archives / (path.name + ".crate")).is_file() or
                           (archives / (path.name + ".crate")).is_symlink()
                           for path in packages):
        raise SystemExit("Extracted entries do not all have local regular crate archives")

    snapshot = home.parents[5]
    processes = subprocess.check_output(["/bin/ps", "-ax", "-o", "command="], text=True)
    if any(str(snapshot) in line for line in processes.splitlines()):
        raise SystemExit("A current process names the private snapshot")
    holders = subprocess.run(["/usr/sbin/lsof", "-Fn", "+D", str(sources)], capture_output=True, text=True)
    if holders.returncode != 1 or holders.stdout or holders.stderr:
        raise SystemExit("The extracted-source cache is open or its holder scan was incomplete")

    before = shutil.disk_usage(sources).free
    shutil.rmtree(sources)
    after = shutil.disk_usage(archives).free
    print(json.dumps({"extractedCratesRemoved": len(packages), "localArchivesKept": len(packages),
                      "hostFreeBytesBefore": before, "hostFreeBytesAfter": after,
                      "hostFreeBytesDelta": after - before}))
