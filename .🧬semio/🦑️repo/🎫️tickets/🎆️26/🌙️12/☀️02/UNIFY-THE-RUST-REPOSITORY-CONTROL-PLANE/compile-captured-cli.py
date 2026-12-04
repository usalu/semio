"""🦀 Compile an independently verified checkout for native release-profile measurements."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import signal
import subprocess
import sys
import time

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
evidence=generated/os.environ.get("SEMIO_CHECKPOINT_NAME","")
assert evidence==generated or evidence.parent==generated and evidence.name.isidentifier()
observation=json.loads((evidence/"current-source-capture.json").read_text())
cut=Path(observation["root"])
assert observation["digest"]==hashlib.sha256((cut/".snapshot.rows").read_bytes()).hexdigest()
assert observation["lock"]==hashlib.sha256((cut/"Cargo.lock").read_bytes()).hexdigest()
manifest=next(cut.glob("🧰*/🛍*/🦑*/🔨*/⌨*cli/📦*packages/🦀*rust/Cargo.toml"))
target=evidence/"optimized-checkpoint"
cargo=Path(sys.argv[1])
env=dict(os.environ,CARGO_HOME=str(generated/"cargo-home"),CARGO_TARGET_DIR=str(target),CARGO_BUILD_BUILD_DIR=str(generated/"opt-build"),CARGO_INCREMENTAL="0",
         SEMIO_WORKSPACE_ROOT=str(cut),RUSTC=str(cargo.with_name("rustc")),RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="")
started=time.monotonic()
with (evidence/"compile-captured-cli.log").open("wb") as out:
    proc=subprocess.Popen([cargo,"build","--offline","--locked","--release","--jobs","3","--manifest-path",manifest,"--bin","repo"],
                          cwd=cut,env=env,stdout=out,stderr=subprocess.STDOUT,start_new_session=True)
    print("compile pid",proc.pid,flush=True)
    while proc.poll() is None:
        if shutil.disk_usage(target.parent).free<3*1024**3:
            os.killpg(proc.pid,signal.SIGTERM)
            proc.wait()
            raise RuntimeError("The host reached the ticket compiler free-space stop")
        time.sleep(2)
    if proc.returncode:
        sys.exit(proc.returncode)
binary=target/"release/repo"
digest=hashlib.sha256(binary.read_bytes()).hexdigest()
version=subprocess.run([cargo.with_name("rustc"),"-Vv"],capture_output=True,check=True,text=True).stdout
report=dict(source=observation["digest"],lock=observation["lock"],binary=str(binary),sha256=digest,bytes=binary.stat().st_size,
            seconds=round(time.monotonic()-started,2),compiler=version)
(evidence/"compile-captured-cli.json").write_text(json.dumps(report))
print(json.dumps(report))
