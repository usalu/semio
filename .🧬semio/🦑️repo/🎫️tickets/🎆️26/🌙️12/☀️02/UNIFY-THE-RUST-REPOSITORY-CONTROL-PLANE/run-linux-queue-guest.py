"""🐧 Run the private original JavaScript–Rust lease witness on a Linux ARM64 kernel."""
import gzip, io, os, subprocess, tarfile, zipfile
from pathlib import Path
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
guest=generated/"linux-guest"
proof=generated/"linux-queue-interop/aarch64-unknown-linux-musl/debug/examples/lease-reader-interop"
bundle=generated/"linux-queue-interop.js"
work=generated/"linux-queue-guest"
work.mkdir(exist_ok=True)
output=bytearray()
def entry(name,data,mode):
    numbers=(len(output)+1,mode,0,0,1,0,len(data),0,0,0,0,len(name.encode())+1,0)
    output.extend(b"070701"+"".join(f"{n:08x}" for n in numbers).encode()+name.encode()+b"\0")
    output.extend(bytes((-len(output))%4)); output.extend(data); output.extend(bytes((-len(output))%4))
def file(name,data,executable=False):
    entry(name,data,0o100755 if executable else 0o100644)
file("probe",b"""#!/bin/sh
/bin/busybox mkdir -p /proc /work/g /tmp /dev /sys
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox mknod -m 666 /dev/null c 1 3 2>/dev/null
/bin/busybox mknod -m 666 /dev/zero c 1 5 2>/dev/null
/bin/busybox mknod -m 666 /dev/urandom c 1 9 2>/dev/null
cd /work || exit 1
HOME=/tmp TMPDIR=/tmp SEMIO_LANGUAGE=en SEMIO_QUEUE_INTEROP_BINARY=/lease-reader-interop /usr/bin/bun /lease-interop.js
status=$?
if [ "$status" = 0 ]; then echo SEMIO_LINUX_QUEUE_INTEROP_PASS; else echo SEMIO_LINUX_QUEUE_INTEROP_FAIL:$status; fi
/bin/busybox sync
/bin/busybox poweroff -f
""",True)
file("lease-reader-interop",proof.read_bytes(),True)
file("lease-interop.js",bundle.read_bytes())
entry("🍞️bun",b"",0o40755)
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
file("🍞️bun/🟦️.ts",(root/"🧰️framework/🔨️modules/⚙️runtime/🍞️bun/🟦️.ts").read_bytes())
with zipfile.ZipFile(guest/"bun-linux.zip") as archive: file("usr/bin/bun",archive.read("bun-linux-aarch64-musl/bun"),True)
file("lib/ld-musl-aarch64.so.1",(guest/"guest-musl").read_bytes(),True)
entry("usr/lib/libc.musl-aarch64.so.1",b"/lib/ld-musl-aarch64.so.1",0o120777)
for package in ("libstdc++","libgcc"):
    with tarfile.open(guest/(package+".apk"),"r:gz",ignore_zeros=True) as archive:
        for member in archive:
            if not member.name.startswith("usr/lib/"): continue
            if member.issym(): entry(member.name,member.linkname.encode(),0o120777)
            elif member.isfile(): file(member.name,archive.extractfile(member).read(),True)
entry("TRAILER!!!",b"",0)
base=(guest/"initramfs").read_bytes()
initrd=work/"initrd"
initrd.write_bytes(base+bytes((-len(base))%4)+gzip.compress(bytes(output),compresslevel=2,mtime=0))
serial=work/"serial.log"
command=[str(guest/"vfkit"),"--cpus","2","--memory","768","--kernel",str(guest/"Image"),"--initrd",str(initrd),"--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device","virtio-serial,logFilePath="+str(serial)]
with (work/"virtualizer.log").open("wb") as stream:
    run=subprocess.run(command,cwd=work,stdout=stream,stderr=subprocess.STDOUT,timeout=145)
text=serial.read_text(errors="replace")
print("\n".join(text.splitlines()[-25:]))
assert run.returncode==0 and "SEMIO_LINUX_QUEUE_INTEROP_PASS" in text
