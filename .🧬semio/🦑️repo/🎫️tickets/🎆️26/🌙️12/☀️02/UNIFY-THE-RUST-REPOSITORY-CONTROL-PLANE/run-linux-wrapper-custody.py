"""🐧️ Verifies exact compiler-wrapper broker loss inside the existing local ARM64 Linux guest."""
from pathlib import Path
import gzip
import importlib.util
import json
import os
import subprocess
import sys
import tempfile

sys.dont_write_bytecode=True
ticket=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("admitted_guest",ticket/"run-linux-owned-child-guest.py")
guest=importlib.util.module_from_spec(spec)
spec.loader.exec_module(guest)
generated=guest.GENERATED
routes=guest.ROUTES
resources=guest.GUEST
grant=os.environ["SEMIO_HOST_CAPACITY_GRANT"]
plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"]==grant and plan["memoryMegabytes"]>=1024
wrapper=generated/"compiler-wrapper-linux-custody"
compiler=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker=generated/"linux-lease-cc"
lld=compiler/"lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld"
input_source=ticket/"probe-wrapper-linux.rs"
actor=generated/"compiler-wrapper-guest-actor"
subprocess.run([compiler/"bin/rustc","--edition=2024","--target",guest.TARGET,"-C",f"linker={linker}","-C",
                f"link-arg=-fuse-ld={lld}","-C","target-feature=+crt-static",input_source,"-o",actor],check=True)
paths=[wrapper,actor,input_source,Path(__file__),resources/"Image",resources/"initramfs",resources/"vfkit"]
witness=guest.witness(paths)
for executable in (wrapper,actor):
    guest.static_arm64_elf(executable.read_bytes())
proc=b"""#!/bin/sh
set -eu
trap '/bin/busybox poweroff -f' EXIT
/bin/busybox mkdir -p /proc /tmp
/bin/busybox mount -t proc proc /proc
/bin/busybox uname -smr
/broker-actor
"""
archive=b"".join(guest.newc(name,data,mode,i) for i,(name,data,mode) in enumerate((
 ("probe",proc,0o100755),("compiler",actor.read_bytes(),0o100755),("broker-actor",actor.read_bytes(),0o100755),
 ("wrapper",wrapper.read_bytes(),0o100755),("TRAILER!!!",b"",0)),1))
with tempfile.TemporaryDirectory(prefix="compiler-vm-",dir=generated) as scratch:
    root=Path(scratch)
    base=(resources/"initramfs").read_bytes()
    initrd=root/"initrd"
    initrd.write_bytes(base+bytes((-len(base))%4)+gzip.compress(archive,compresslevel=2,mtime=0))
    serial_path=root/"serial"
    cmd=[resources/"vfkit","--cpus","1","--memory","768","--kernel",resources/"Image","--initrd",initrd,
         "--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device",f"virtio-serial,logFilePath={serial_path}"]
    result=subprocess.run(cmd,cwd=root,capture_output=True,timeout=60)
    serial=serial_path.read_text(encoding="utf-8",errors="replace")
    serial_receipt=routes/"compiler-wrapper-custody-linux-serial.log"
    serial_receipt.write_text(serial)
    assert result.returncode==0 and "SEMIO_COMPILER_WRAPPER_LINUX_PASS" in serial, serial[-4500:]
    assert witness==guest.witness(paths)
    record={"virtualizerExit":result.returncode,"grant":grant,"materialSha256":witness,"initrdSha256":guest.digest(initrd),
            "serialSha256":guest.digest(serial_receipt),"networkDevices":0,
            "marker":next(line for line in serial.splitlines() if "SEMIO_COMPILER_WRAPPER_LINUX_PASS" in line)}
    (routes/"compiler-wrapper-custody-linux-guest.json").write_text(json.dumps(record,ensure_ascii=False,indent=2)+"\n")
    print(record["marker"])
