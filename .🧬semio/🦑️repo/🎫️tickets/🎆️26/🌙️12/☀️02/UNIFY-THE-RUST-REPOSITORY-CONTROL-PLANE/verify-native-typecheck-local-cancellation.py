import os
from pathlib import Path
import signal
import subprocess
import sys
import time

native, area = map(Path, sys.argv[1:3])
source = area / "typecheck-compiler" / "passing.ts"
out = area / "local-cancel.out"
log = area / "local-cancel.log"
env = dict(os.environ, SEMIO_LANGUAGE="de", SEMIO_REPO_PROFILE="1",
           SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_TYPECHECK_CACHE=str(area / "cancel-cache"))
with out.open("wb") as stdout, log.open("wb") as stderr:
    with subprocess.Popen([native,"typecheck","--local","--no-importers","--json",source],
                          env=env,stdout=stdout,stderr=stderr) as child:
        expires = time.monotonic() + 8
        while child.poll() is None and "Dateien (" not in log.read_text():
            if time.monotonic() > expires:
                child.send_signal(signal.SIGINT)
                child.wait(timeout=10)
                raise SystemExit("Native compiler stage did not start")
            time.sleep(0.01)
        assert child.poll() is None
        began = time.monotonic()
        child.send_signal(signal.SIGINT)
        status = child.wait(timeout=10)
assert status == 2, (status, log.read_text())
assert out.stat().st_size == 0
assert "Die Typprüfung wurde abgebrochen" in log.read_text()
print(f"local workflow cancelled with exit {status} in {(time.monotonic()-began)*1000:.0f} ms; zero stdout")
