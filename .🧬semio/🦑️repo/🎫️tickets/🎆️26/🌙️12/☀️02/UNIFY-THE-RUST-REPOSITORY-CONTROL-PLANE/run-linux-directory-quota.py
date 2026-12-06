"""🐧 Run the exact native directory quota tests inside the existing ARM64 Linux guest."""
from pathlib import Path
import gzip
import hashlib
import json
import os
import re
import struct
import shutil
import subprocess
import sys
import tempfile

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
guest=generated/"linux-guest"
proofs=generated/"routes"
test=Path(sys.argv[1]).resolve(strict=True)
oci="--oci" in sys.argv[2:]
plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"]==os.environ["SEMIO_HOST_CAPACITY_GRANT"] and plan["memoryMegabytes"]>=(3584 if oci else 1024)
body=test.read_bytes()
assert body[:4]==b"\x7fELF" and body[4:6]==b"\x02\x01" and struct.unpack_from("<H",body,18)[0]==183
program_headers=struct.unpack_from("<Q",body,32)[0]
entry_size,entry_count=struct.unpack_from("<HH",body,54)
assert all(struct.unpack_from("<I",body,program_headers+i*entry_size)[0]!=3 for i in range(entry_count))
init=b"""#!/usr/bin/busybox sh
set -eu
bb=/usr/bin/busybox
finish() { code=$?; echo DIRECTORY_QUOTA_EXIT $code; $bb poweroff -f; }
trap finish EXIT
$bb mount -t proc proc /proc
$bb mkdir -p /tmp/quota /dev
[ -c /dev/zero ] || $bb mknod /dev/zero c 1 5
$bb mount -t tmpfs -o size=32m tmpfs /tmp/quota
echo DIRECTORY_QUOTA_KERNEL $($bb uname -srm)
SEMIO_TEST_ARTIFACT_DIR=/tmp/quota /quota-tests directory_quota --nocapture --test-threads=1
oracle=/tmp/quota/oracle
$bb mkdir -p "$oracle/nested"
$bb dd if=/dev/zero of="$oracle/nested/data" bs=65536 count=1
$bb ln "$oracle/nested/data" "$oracle/hard"
$bb dd if=/dev/zero of="$oracle/sparse" bs=1 count=0 seek=262144
$bb ln -s nested/data "$oracle/symlink"
echo DIRECTORY_QUOTA_ORACLE $($bb du -skx "$oracle" | $bb cut -f1)
"""
def record(name,data,mode,i):
    leaf=name.encode()+b"\0"
    fields=[i,mode,0,0,1,0,len(data),0,0,0,0,len(leaf),0]
    header=b"070701"+b"".join(f"{n:08x}".encode() for n in fields)+leaf
    return header+bytes((-len(header))%4)+data+bytes((-len(data))%4)
extra=[]
base_oci=generated/"devcontainer-base"
if oci:
    scripts=init.decode().split("echo DIRECTORY_QUOTA_KERNEL",1)[1]
    fixture="echo DIRECTORY_QUOTA_KERNEL"+scripts
    program='''set -eu
. /etc/os-release
test "$VERSION_ID" = 24.04
test "$(id -un)" = vscode
test "$PWD" = /workspaces/semio
printf 'DIRECTORY_QUOTA_DEVCONTAINER %s %s\n' "$VERSION_ID" "$(id -u)"
mkdir -p /tmp/quota
'''+fixture.replace("$bb ","").replace("/quota-tests","/usr/local/bin/semio-directory-quota-test")
    config={"ociVersion":"1.0.2","root":{"path":"/oci-root","readonly":False},
            "process":{"terminal":False,"cwd":"/workspaces/semio","user":{"uid":1000,"gid":1000},
                       "env":["PATH=/usr/bin:/bin","HOME=/home/vscode","DEVCONTAINER=true"],"args":["/bin/bash","-ec",program]},
            "mounts":[{"destination":"/proc","type":"proc","source":"proc"},
                      {"destination":"/dev","type":"tmpfs","source":"tmpfs","options":["nosuid","strictatime","mode=755","size=65536k"]},
                      {"destination":"/tmp","type":"tmpfs","source":"tmpfs","options":["mode=1777","size=64m"]}],
            "linux":{"namespaces":[{"type":kind} for kind in ("pid","network","mount","ipc","uts")]}}
    extra=[("runc",(base_oci/"runc").read_bytes(),0o100755),("bundle",b"",0o40755),("bundle/config.json",json.dumps(config).encode(),0o100600),
           ("oci-root/usr/local/bin/semio-directory-quota-test",body,0o100755)]
    init=b"""#!/usr/bin/busybox sh
set -eu
bb=/usr/bin/busybox
finish() { code=$?; echo DIRECTORY_QUOTA_EXIT $code; $bb poweroff -f; }
trap finish EXIT
$bb mount -t proc proc /proc
$bb mkdir -p /sys/fs/cgroup /run/runc /oci-root/workspaces/semio
$bb mount -t cgroup2 cgroup2 /sys/fs/cgroup
$bb chown 1000:1000 /oci-root/workspaces/semio
/runc --root /run/runc run --no-pivot --bundle /bundle semio-directory-quota
"""
else:
    extra=[("quota-tests",body,0o100755)]
overlay=b"".join(record(name,data,mode,i) for i,(name,data,mode) in enumerate(
    [("quota-init",init,0o100755),*extra,("TRAILER!!!",b"",0)],1))
with tempfile.TemporaryDirectory(prefix="linux-quota-",dir=generated) as scratch:
    root=Path(scratch)
    base=(guest/"initramfs").read_bytes()
    initrd=root/"initrd"
    if oci:
        budget=(base_oci/"rootfs.cpio.gz").stat().st_size+len(base)+len(overlay)+1048576
        if shutil.disk_usage(root).free<(4096<<20)+budget:
            raise SystemExit("Available physical space cannot stage the devcontainer capsule above the guarded release floor")
    with initrd.open("wb") as stream:
        stream.write(base+bytes((-len(base))%4))
        if oci:
            with (base_oci/"rootfs.cpio.gz").open("rb") as layer:
                shutil.copyfileobj(layer,stream,1<<20)
            stream.write(bytes((-stream.tell())%4))
        stream.write(gzip.compress(overlay,compresslevel=2,mtime=0))
    serial=root/"serial.log"
    command=[str(guest/"vfkit"),"--cpus","2","--memory","768","--kernel",str(guest/"Image"),"--initrd",str(initrd),
             "--kernel-cmdline","console=hvc0 rdinit=/quota-init panic=-1","--device","virtio-serial,logFilePath="+str(serial)]
    if oci:
        command[command.index("--memory")+1]="3072"
        command.extend(["--device","virtio-rng"])
    result=subprocess.run(command,cwd=root,capture_output=True,timeout=100)
    observed=serial.read_text(errors="replace") if serial.exists() else ""
    (proofs/("linux-directory-quota-devcontainer.serial" if oci else "linux-directory-quota-guest.serial")).write_text(observed)
    for line in (result.stdout,result.stderr):
        if line: print(line.decode(errors="replace"))
    assert result.returncode==0 and "DIRECTORY_QUOTA_EXIT 0" in observed,observed[-5500:]
    digest=hashlib.sha256(body).hexdigest()
    actual=json.loads(re.search(r"DIRECTORY_QUOTA_LIVE (\{[^\n]*\})",observed,re.M).group(1).strip())
    oracle=int(re.search(r"^DIRECTORY_QUOTA_ORACLE (\d+)",observed,re.M).group(1))*1024
    kernel=re.search(r"^DIRECTORY_QUOTA_KERNEL (.+)$",observed,re.M).group(1).strip()
    assert (actual["allocatedBytes"]+1023)//1024*1024==oracle,(actual,oracle)
    assert "test result: ok. 2 passed" in observed, observed[-5000:]
    if oci: assert "DIRECTORY_QUOTA_DEVCONTAINER 24.04 1000" in observed,observed[-5500:]
    print(json.dumps({"testBinary":str(test),"sha256":digest,"kernel":kernel,"allocation":actual,"independentAllocatedBytes":oracle,"devcontainer":oci,"status":0}))
